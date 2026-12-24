mod painter;

use deadeye::canvas::Area;
use deadeye::profiles::Profile;
use gpui::{Pixels, Rems};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
	TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME,
	VK_RETURN, VK_SPACE, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
	DefWindowProcW, DestroyWindow, SW_SHOW, SetForegroundWindow, ShowWindow,
	WA_INACTIVE, WHEEL_DELTA, WM_ACTIVATE, WM_KEYDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
	WM_MOUSEWHEEL, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows_sys::w;

use super::events::{self, Event};
use super::monitors::monitor_at;
use super::native_window::{create_window, present};
use super::{high_word, low_word};
use crate::platform::text_scale_factor;
use crate::settings_window::theme;
use painter::{MenuFont, Painter};

const MAX_PROFILE_ROWS: usize = 10;

pub struct MenuContent {
	pub is_crosshair_shown: bool,
	pub starts_with_windows: bool,
	pub profiles: Vec<Profile>,
	pub selected_profile: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuCommand {
	ShowCrosshair(bool),
	SelectProfile(String),
	StartWithWindows(bool),
	OpenSettings,
	Exit,
	Close,
}

pub struct MenuEvent {
	/// The address of the window handle, because a closed menu can leave events.
	window: usize,
	kind: MenuEventKind,
}

enum MenuEventKind {
	PointerMoved { x: i32, y: i32 },
	PointerLeft,
	Released { x: i32, y: i32 },
	KeyPressed(u16),
	Scrolled { is_up: bool },
	Deactivated,
}

/// The menu of the tray icon, in the style of the settings window. It exists only
/// while it is open.
pub struct TrayMenu {
	window: HWND,
	content: MenuContent,
	position: POINT,
	size: SIZE,
	metrics: Metrics,
	font: MenuFont,
	/// The most profiles that fit on the monitor. The others need scrolling.
	max_visible_profiles: usize,
	first_visible_profile: usize,
	highlighted: Option<usize>,
	is_keyboard_used: bool,
}

/// The lengths of the theme in physical pixels.
#[derive(Clone, Copy)]
struct Metrics {
	monitor_scale: f32,
	rem_size: f32,
}

enum Item {
	Switch { label: &'static str, is_on: bool, command: MenuCommand },
	Profile { profile: Profile, is_selected: bool },
	Command { label: &'static str, command: MenuCommand },
}

struct PlacedItem {
	item: Item,
	area: Area,
}

struct Layout {
	items: Vec<PlacedItem>,
	/// The label above the profiles.
	profile_label: Area,
	/// The lines between the groups of items.
	separators: Vec<Area>,
	height: f32,
}

impl TrayMenu {
	/// `anchor` is the place of the tray icon.
	pub fn open(anchor: POINT, content: MenuContent) -> Option<Self> {
		let window = create_window(
			w!("DeadeyeTrayMenu"),
			follow_message,
			WS_POPUP,
			WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
		)?;
		let monitor = monitor_at(anchor);
		let metrics = Metrics {
			monitor_scale: monitor.scale_factor,
			rem_size: theme::BASE_TEXT_SIZE
				* monitor.scale_factor
				* text_scale_factor(),
		};
		let work_height = monitor.work_area.bottom - monitor.work_area.top;
		let mut menu = Self {
			window,
			content,
			position: anchor,
			size: SIZE::default(),
			metrics,
			font: MenuFont::load(metrics),
			max_visible_profiles: 1,
			first_visible_profile: 0,
			highlighted: None,
			is_keyboard_used: false,
		};
		menu.max_visible_profiles = menu.count_visible_profiles(work_height);
		menu.reveal_selected_profile();
		menu.size = menu.measure();
		menu.position = place_near(anchor, menu.size, monitor.work_area);
		menu.draw();
		// SAFETY: The window belongs to this thread.
		unsafe {
			ShowWindow(window, SW_SHOW);
			// A click elsewhere then deactivates the menu, which closes it.
			SetForegroundWindow(window);
		}
		Some(menu)
	}

	pub fn update(&mut self, content: MenuContent) {
		self.content = content;
		self.draw();
	}

	/// Returns the command that the event chose.
	pub fn follow(&mut self, event: &MenuEvent) -> Option<MenuCommand> {
		if event.window != self.window.addr() {
			return None;
		}
		match event.kind {
			MenuEventKind::PointerMoved { x, y } => {
				let item = self.item_at(x, y);
				self.highlight(item, false);
			},
			MenuEventKind::PointerLeft => self.highlight(None, false),
			MenuEventKind::Released { x, y } => {
				return self.item_at(x, y).and_then(|index| self.command_of(index));
			},
			MenuEventKind::KeyPressed(key) => return self.follow_key(key),
			MenuEventKind::Scrolled { is_up } => {
				self.scroll(is_up);
			},
			MenuEventKind::Deactivated => return Some(MenuCommand::Close),
		}
		None
	}

	fn follow_key(&mut self, key: u16) -> Option<MenuCommand> {
		match key {
			VK_ESCAPE => return Some(MenuCommand::Close),
			VK_RETURN | VK_SPACE => {
				return self.highlighted.and_then(|index| self.command_of(index));
			},
			VK_HOME => self.highlight(Some(0), true),
			VK_END => {
				let last = self.layout().items.len() - 1;
				self.highlight(Some(last), true);
			},
			VK_UP | VK_DOWN => {
				let next = self.next_item(key == VK_UP);
				self.highlight(Some(next), true);
			},
			_ => {},
		}
		None
	}

	/// The item above or below. The profiles scroll at their edge.
	fn next_item(&mut self, is_up: bool) -> usize {
		// The switch of the crosshair is before the profiles.
		let first_profile = 1;
		let last_profile = self.visible_profiles().count();
		let last = self.layout().items.len() - 1;
		let Some(current) = self.highlighted else {
			return if is_up { last } else { 0 };
		};
		let edge = if is_up { first_profile } else { last_profile };
		if current == edge && self.scroll(is_up) {
			return current;
		}
		if is_up {
			current.checked_sub(1).unwrap_or(last)
		} else {
			(current + 1) % (last + 1)
		}
	}

	fn visible_profiles(&self) -> impl Iterator<Item = &Profile> {
		self.content
			.profiles
			.iter()
			.skip(self.first_visible_profile)
			.take(self.max_visible_profiles)
	}

	/// Returns whether other profiles came into view.
	fn scroll(&mut self, is_up: bool) -> bool {
		let last_start =
			self.content.profiles.len().saturating_sub(self.max_visible_profiles);
		let before = self.first_visible_profile;
		self.first_visible_profile =
			if is_up { before.saturating_sub(1) } else { (before + 1).min(last_start) };
		let has_moved = self.first_visible_profile != before;
		if has_moved {
			self.draw();
		}
		has_moved
	}

	fn reveal_selected_profile(&mut self) {
		let selected = self
			.content
			.profiles
			.iter()
			.position(|profile| profile.name == self.content.selected_profile)
			.unwrap_or_default();
		self.first_visible_profile =
			(selected + 1).saturating_sub(self.max_visible_profiles);
	}

	fn highlight(&mut self, item: Option<usize>, is_keyboard_used: bool) {
		if (self.highlighted, self.is_keyboard_used) != (item, is_keyboard_used) {
			self.highlighted = item;
			self.is_keyboard_used = is_keyboard_used;
			self.draw();
		}
	}

	fn command_of(&self, index: usize) -> Option<MenuCommand> {
		Some(self.layout().items.get(index)?.item.command())
	}

	fn item_at(&self, x: i32, y: i32) -> Option<usize> {
		let (x, y) = (x as f32, y as f32);
		self.layout().items.iter().position(|placed| {
			let area = placed.area;
			(area.left..area.left + area.width).contains(&x)
				&& (area.top..area.top + area.height).contains(&y)
		})
	}

	fn groups(&self) -> [Vec<Item>; 3] {
		let content = &self.content;
		let show = Item::Switch {
			label: "Enabled",
			is_on: content.is_crosshair_shown,
			command: MenuCommand::ShowCrosshair(!content.is_crosshair_shown),
		};
		let profiles = self.visible_profiles().map(|profile| Item::Profile {
			profile: profile.clone(),
			is_selected: profile.name == content.selected_profile,
		});
		let start = Item::Switch {
			label: "Start with Windows",
			is_on: content.starts_with_windows,
			command: MenuCommand::StartWithWindows(!content.starts_with_windows),
		};
		let open = Item::Command {
			label: "Open settings",
			command: MenuCommand::OpenSettings,
		};
		let exit = Item::Command { label: "Exit", command: MenuCommand::Exit };
		[vec![show], profiles.collect(), vec![start, open, exit]]
	}

	fn layout(&self) -> Layout {
		let metrics = self.metrics;
		let border = metrics.pixels(theme::tray_menu::BORDER_WIDTH);
		let padding = metrics.rems(theme::tray_menu::PADDING);
		let width = metrics.rems(theme::tray_menu::WIDTH) - 2.0 * border;
		let place = |top, height| Area { left: border, top, width, height };
		let mut layout = Layout {
			items: Vec::new(),
			profile_label: Area::default(),
			separators: Vec::new(),
			height: border,
		};
		for (index, group) in self.groups().into_iter().enumerate() {
			if index > 0 {
				layout.separators.push(place(layout.height, border));
				layout.height += border;
			}
			layout.height += padding;
			if matches!(group.first(), Some(Item::Profile { .. })) {
				let height = metrics.rems(theme::tray_menu::LABEL_HEIGHT);
				layout.profile_label = place(layout.height, height);
				layout.height += height;
			}
			for item in group {
				let height = metrics.rems(item.height());
				layout
					.items
					.push(PlacedItem { item, area: place(layout.height, height) });
				layout.height += height;
			}
			layout.height += padding;
		}
		layout.height += border;
		layout
	}

	#[expect(
		clippy::cast_possible_truncation,
		clippy::cast_sign_loss,
		reason = "The number of rows on a monitor is small and not negative."
	)]
	fn count_visible_profiles(&self, work_height: i32) -> usize {
		let row_height = self.metrics.rems(theme::tray_menu::PROFILE_ROW_HEIGHT);
		let visible_height = row_height * self.visible_profiles().count() as f32;
		let other_height = self.layout().height - visible_height;
		let rows = (work_height as f32 - other_height) / row_height;
		(rows as usize).clamp(1, MAX_PROFILE_ROWS)
	}

	#[expect(clippy::cast_possible_truncation, reason = "A menu is small.")]
	fn measure(&self) -> SIZE {
		SIZE {
			cx: self.metrics.rems(theme::tray_menu::WIDTH) as i32,
			cy: self.layout().height as i32,
		}
	}

	fn draw(&self) {
		present(self.window, self.position, self.size, |context, pixels| {
			Painter::new(context, self).paint(pixels);
		});
	}
}

impl Drop for TrayMenu {
	fn drop(&mut self) {
		// SAFETY: The window belongs to this thread, and nothing uses it after this.
		unsafe { DestroyWindow(self.window) };
	}
}

impl Item {
	fn command(&self) -> MenuCommand {
		match self {
			Self::Switch { command, .. } | Self::Command { command, .. } => {
				command.clone()
			},
			Self::Profile { profile, .. } => {
				MenuCommand::SelectProfile(profile.name.clone())
			},
		}
	}

	fn height(&self) -> Rems {
		match self {
			Self::Profile { .. } => theme::tray_menu::PROFILE_ROW_HEIGHT,
			Self::Switch { .. } | Self::Command { .. } => theme::tray_menu::ROW_HEIGHT,
		}
	}
}

impl Metrics {
	/// Whole pixels, so that straight edges stay sharp.
	fn rems(self, length: Rems) -> f32 {
		(length.0 * self.rem_size).round()
	}

	/// At least one pixel, so that no line disappears.
	fn pixels(self, length: Pixels) -> f32 {
		(f32::from(length) * self.monitor_scale).round().max(1.0)
	}
}

/// Opens to the right of the icon, and above it in the lower half of the monitor. The
/// menu moves as far as it needs to stay on the monitor and off the taskbar.
fn place_near(anchor: POINT, size: SIZE, work_area: RECT) -> POINT {
	let is_in_lower_half = anchor.y > i32::midpoint(work_area.top, work_area.bottom);
	let top = if is_in_lower_half { anchor.y - size.cy } else { anchor.y };
	POINT {
		x: anchor.x.min(work_area.right - size.cx).max(work_area.left),
		y: top.min(work_area.bottom - size.cy).max(work_area.top),
	}
}

unsafe extern "system" fn follow_message(
	window: HWND,
	message: u32,
	wparam: WPARAM,
	lparam: LPARAM,
) -> LRESULT {
	let (x, y) = (low_word(lparam).into(), high_word(lparam).into());
	let kind = match message {
		WM_MOUSEMOVE => {
			let mut request = TRACKMOUSEEVENT {
				cbSize: u32::try_from(size_of::<TRACKMOUSEEVENT>()).unwrap_or_default(),
				dwFlags: TME_LEAVE,
				hwndTrack: window,
				dwHoverTime: 0,
			};
			// SAFETY: The request outlives the call.
			unsafe { TrackMouseEvent(&raw mut request) };
			MenuEventKind::PointerMoved { x, y }
		},
		WM_MOUSELEAVE => MenuEventKind::PointerLeft,
		WM_LBUTTONUP => MenuEventKind::Released { x, y },
		WM_KEYDOWN => {
			MenuEventKind::KeyPressed(low_word(wparam.cast_signed()).cast_unsigned())
		},
		WM_MOUSEWHEEL => {
			let distance = i32::from(high_word(wparam.cast_signed()));
			if distance.unsigned_abs() < WHEEL_DELTA {
				return 0;
			}
			MenuEventKind::Scrolled { is_up: distance > 0 }
		},
		WM_ACTIVATE
			if u32::from(low_word(wparam.cast_signed()).cast_unsigned())
				== WA_INACTIVE =>
		{
			MenuEventKind::Deactivated
		},
		// SAFETY: The arguments are those that Windows passed.
		_ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
	};
	events::push(Event::Menu(MenuEvent { window: window.addr(), kind }));
	0
}
