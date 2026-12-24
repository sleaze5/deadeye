mod painter;

use deadeye::canvas::Area;
use deadeye::profiles::Profile;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
	TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME,
	VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_UP,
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
use painter::{Fonts, Painter};

const COLUMN_COUNT: usize = 2;
const MAX_TILE_ROWS: usize = 3;
/// The rows for the crosshair, the start with Windows, the settings, and the exit.
const ROW_COUNT: f32 = 4.0;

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
	fonts: Fonts,
	/// The most rows of profiles that fit on the monitor.
	max_tile_rows: usize,
	first_tile_row: usize,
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
	Tile { profile: Profile, is_selected: bool },
	Command { label: &'static str, command: MenuCommand },
}

struct PlacedItem {
	item: Item,
	area: Area,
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
			fonts: Fonts::load(metrics),
			max_tile_rows: metrics.count_tile_rows(work_height),
			first_tile_row: 0,
			highlighted: None,
			is_keyboard_used: false,
		};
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
				let last = self.items().len() - 1;
				self.highlight(Some(last), true);
			},
			VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT => {
				let next = self.next_item(key);
				self.highlight(Some(next), true);
			},
			_ => {},
		}
		None
	}

	/// The item that an arrow key moves to. The profiles scroll at their edge.
	fn next_item(&mut self, key: u16) -> usize {
		let tile_count = self.visible_profiles().count();
		// The switch of the crosshair is before the profiles.
		let (first_tile, last_tile) = (1, tile_count);
		let last = self.items().len() - 1;
		let Some(current) = self.highlighted else {
			return if key == VK_UP { last } else { 0 };
		};
		if !(first_tile..=last_tile).contains(&current) {
			return match key {
				VK_UP => current.checked_sub(1).unwrap_or(last),
				VK_DOWN => (current + 1) % (last + 1),
				_ => current,
			};
		}
		let tile = current - first_tile;
		let (row, column) = (tile / COLUMN_COUNT, tile % COLUMN_COUNT);
		let last_row = (tile_count - 1) / COLUMN_COUNT;
		match key {
			VK_LEFT if column > 0 => current - 1,
			VK_RIGHT if column + 1 < COLUMN_COUNT => (current + 1).min(last_tile),
			VK_UP if row > 0 => current - COLUMN_COUNT,
			VK_DOWN if row < last_row => (current + COLUMN_COUNT).min(last_tile),
			VK_UP | VK_DOWN if self.scroll(key == VK_UP) => {
				current.min(self.visible_profiles().count())
			},
			VK_UP => first_tile - 1,
			VK_DOWN => last_tile + 1,
			_ => current,
		}
	}

	fn tile_row_count(&self) -> usize {
		self.content.profiles.len().div_ceil(COLUMN_COUNT)
	}

	fn visible_tile_rows(&self) -> usize {
		self.tile_row_count().min(self.max_tile_rows)
	}

	fn visible_profiles(&self) -> impl Iterator<Item = &Profile> {
		self.content
			.profiles
			.iter()
			.skip(self.first_tile_row * COLUMN_COUNT)
			.take(self.max_tile_rows * COLUMN_COUNT)
	}

	/// Returns whether other profiles came into view.
	fn scroll(&mut self, is_up: bool) -> bool {
		let last_start = self.tile_row_count() - self.visible_tile_rows();
		let before = self.first_tile_row;
		self.first_tile_row =
			if is_up { before.saturating_sub(1) } else { (before + 1).min(last_start) };
		let has_moved = self.first_tile_row != before;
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
		self.first_tile_row =
			(selected / COLUMN_COUNT + 1).saturating_sub(self.max_tile_rows);
	}

	fn highlight(&mut self, item: Option<usize>, is_keyboard_used: bool) {
		if (self.highlighted, self.is_keyboard_used) != (item, is_keyboard_used) {
			self.highlighted = item;
			self.is_keyboard_used = is_keyboard_used;
			self.draw();
		}
	}

	fn command_of(&self, index: usize) -> Option<MenuCommand> {
		Some(self.items().get(index)?.item.command())
	}

	fn item_at(&self, x: i32, y: i32) -> Option<usize> {
		let (x, y) = (x as f32, y as f32);
		self.items().iter().position(|placed| {
			let area = placed.area;
			(area.left..area.left + area.width).contains(&x)
				&& (area.top..area.top + area.height).contains(&y)
		})
	}

	fn items(&self) -> Vec<PlacedItem> {
		let content = &self.content;
		let metrics = self.metrics;
		let padding = metrics.rems(theme::tray_menu::PADDING);
		let row_height = metrics.rems(theme::tray_menu::ROW_HEIGHT);
		let row_width = metrics.rems(theme::tray_menu::WIDTH) - 2.0 * padding;
		let tiles_height = metrics.tiles_height(self.visible_tile_rows());
		let place_row = |index: usize, item: Item| {
			let tiles_above = if index > 0 { tiles_height } else { 0.0 };
			let top = padding + index as f32 * row_height + tiles_above;
			let area =
				Area { left: padding, top, width: row_width, height: row_height };
			PlacedItem { item, area }
		};
		let show = place_row(
			0,
			Item::Switch {
				label: "Show in game",
				is_on: content.is_crosshair_shown,
				command: MenuCommand::ShowCrosshair(!content.is_crosshair_shown),
			},
		);
		let tiles = self.visible_profiles().enumerate().map(|(index, profile)| {
			let is_selected = profile.name == content.selected_profile;
			PlacedItem {
				item: Item::Tile { profile: profile.clone(), is_selected },
				area: metrics.tile_area(
					index,
					padding,
					padding + row_height,
					row_width,
				),
			}
		});
		let start = place_row(
			1,
			Item::Switch {
				label: "Start with Windows",
				is_on: content.starts_with_windows,
				command: MenuCommand::StartWithWindows(!content.starts_with_windows),
			},
		);
		let open = place_row(
			2,
			Item::Command {
				label: "Open settings",
				command: MenuCommand::OpenSettings,
			},
		);
		let exit =
			place_row(3, Item::Command { label: "Exit", command: MenuCommand::Exit });
		std::iter::once(show).chain(tiles).chain([start, open, exit]).collect()
	}

	#[expect(clippy::cast_possible_truncation, reason = "A menu is small.")]
	fn measure(&self) -> SIZE {
		let padding = self.metrics.rems(theme::tray_menu::PADDING);
		let bottom = self
			.items()
			.last()
			.map_or(0.0, |placed| placed.area.top + placed.area.height);
		SIZE {
			cx: self.metrics.rems(theme::tray_menu::WIDTH) as i32,
			cy: (bottom + padding) as i32,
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
			Self::Tile { profile, .. } => {
				MenuCommand::SelectProfile(profile.name.clone())
			},
		}
	}
}

impl Metrics {
	/// Whole pixels, so that straight edges stay sharp.
	fn rems(self, length: gpui::Rems) -> f32 {
		(length.0 * self.rem_size).round()
	}

	/// At least one pixel, so that no line disappears.
	fn pixels(self, length: f32) -> f32 {
		(length * self.monitor_scale).round().max(1.0)
	}

	fn tile_area(self, index: usize, left: f32, top: f32, row_width: f32) -> Area {
		let gap = self.rems(theme::tray_menu::TILE_GAP);
		let width = ((row_width - gap) / COLUMN_COUNT as f32).floor();
		let height = self.rems(theme::tray_menu::TILE_HEIGHT);
		let (row, column) = (index / COLUMN_COUNT, index % COLUMN_COUNT);
		Area {
			left: if column == 0 { left } else { left + row_width - width },
			top: top + gap + row as f32 * (height + gap),
			width,
			height,
		}
	}

	/// The tiles with the gaps around them.
	fn tiles_height(self, row_count: usize) -> f32 {
		let gap = self.rems(theme::tray_menu::TILE_GAP);
		gap + row_count as f32 * (self.rems(theme::tray_menu::TILE_HEIGHT) + gap)
	}

	fn count_tile_rows(self, work_height: i32) -> usize {
		let rows_height = 2.0 * self.rems(theme::tray_menu::PADDING)
			+ ROW_COUNT * self.rems(theme::tray_menu::ROW_HEIGHT);
		(1..=MAX_TILE_ROWS)
			.rev()
			.find(|count| rows_height + self.tiles_height(*count) <= work_height as f32)
			.unwrap_or(1)
	}
}

/// Opens toward the middle of the monitor and stays off the taskbar.
fn place_near(anchor: POINT, size: SIZE, work_area: RECT) -> POINT {
	let place = |anchor: i32, length: i32, start: i32, end: i32| {
		let is_in_second_half = anchor > i32::midpoint(start, end);
		let wanted = if is_in_second_half { anchor - length } else { anchor };
		wanted.min(end - length).max(start)
	};
	POINT {
		x: place(anchor.x, size.cx, work_area.left, work_area.right),
		y: place(anchor.y, size.cy, work_area.top, work_area.bottom),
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
