mod painter;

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
use painter::Painter;

const MAX_VISIBLE_PROFILES: usize = 10;

pub struct MenuContent {
	pub is_crosshair_shown: bool,
	pub starts_with_windows: bool,
	pub profile_names: Vec<String>,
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
	first_profile: usize,
	highlighted: Option<usize>,
	is_keyboard_used: bool,
}

/// The lengths of the theme in physical pixels.
#[derive(Clone, Copy)]
struct Metrics {
	pixel_scale: f32,
	rem_size: f32,
}

enum Row {
	Switch { label: &'static str, is_on: bool, command: MenuCommand },
	Heading(&'static str),
	Profile { name: String, is_selected: bool },
	Command { label: &'static str, command: MenuCommand },
	Separator,
}

struct PlacedRow {
	row: Row,
	bounds: RECT,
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
			pixel_scale: monitor.scale_factor,
			rem_size: theme::BASE_TEXT_SIZE
				* monitor.scale_factor
				* text_scale_factor(),
		};
		let mut menu = Self {
			window,
			content,
			position: anchor,
			size: SIZE::default(),
			metrics,
			first_profile: 0,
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
				let row = self.row_at(x, y);
				self.highlight(row, false);
			},
			MenuEventKind::PointerLeft => self.highlight(None, false),
			MenuEventKind::Released { x, y } => {
				return self.row_at(x, y).and_then(|index| self.command_of(index));
			},
			MenuEventKind::KeyPressed(key) => return self.follow_key(key),
			MenuEventKind::Scrolled { is_up } => self.scroll(is_up),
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
			VK_UP | VK_DOWN | VK_HOME | VK_END => {},
			_ => return None,
		}
		let choices: Vec<usize> = self
			.rows()
			.iter()
			.enumerate()
			.filter_map(|(index, placed)| placed.row.command().map(|_| index))
			.collect();
		let current = self
			.highlighted
			.and_then(|index| choices.iter().position(|choice| *choice == index));
		let last = choices.len() - 1;
		if let Some(current) = current
			&& self.scroll_from(choices[current], key == VK_UP)
		{
			return None;
		}
		let next = match (key, current) {
			(VK_HOME, _) | (VK_DOWN, None) => 0,
			(VK_END, _) | (VK_UP, None) => last,
			(VK_UP, Some(index)) => index.checked_sub(1).unwrap_or(last),
			(_, Some(index)) => (index + 1) % choices.len(),
			(_, None) => 0,
		};
		self.highlight(Some(choices[next]), true);
		None
	}

	/// Scrolls the profiles when the highlight is at their edge, and keeps it there.
	fn scroll_from(&mut self, row: usize, is_up: bool) -> bool {
		let rows = self.rows();
		let is_profile = |index: Option<usize>| {
			index
				.and_then(|index| rows.get(index))
				.is_some_and(|placed| matches!(placed.row, Row::Profile { .. }))
		};
		let next = if is_up { row.checked_sub(1) } else { Some(row + 1) };
		let is_at_edge = is_profile(Some(row)) && !is_profile(next);
		let before = self.first_profile;
		if is_at_edge {
			self.scroll(is_up);
		}
		self.first_profile != before
	}

	fn scroll(&mut self, is_up: bool) {
		let last_start =
			self.content.profile_names.len().saturating_sub(MAX_VISIBLE_PROFILES);
		self.first_profile = if is_up {
			self.first_profile.saturating_sub(1)
		} else {
			(self.first_profile + 1).min(last_start)
		};
		self.draw();
	}

	fn reveal_selected_profile(&mut self) {
		let selected = self
			.content
			.profile_names
			.iter()
			.position(|name| *name == self.content.selected_profile)
			.unwrap_or_default();
		self.first_profile = (selected + 1).saturating_sub(MAX_VISIBLE_PROFILES);
	}

	fn highlight(&mut self, row: Option<usize>, is_keyboard_used: bool) {
		if (self.highlighted, self.is_keyboard_used) != (row, is_keyboard_used) {
			self.highlighted = row;
			self.is_keyboard_used = is_keyboard_used;
			self.draw();
		}
	}

	fn command_of(&self, index: usize) -> Option<MenuCommand> {
		self.rows().get(index)?.row.command()
	}

	fn row_at(&self, x: i32, y: i32) -> Option<usize> {
		self.rows().iter().position(|placed| {
			let bounds = placed.bounds;
			let is_inside = (bounds.left..bounds.right).contains(&x)
				&& (bounds.top..bounds.bottom).contains(&y);
			is_inside && placed.row.command().is_some()
		})
	}

	fn rows(&self) -> Vec<PlacedRow> {
		let content = &self.content;
		let profiles = content
			.profile_names
			.iter()
			.skip(self.first_profile)
			.take(MAX_VISIBLE_PROFILES)
			.map(|name| Row::Profile {
				name: name.clone(),
				is_selected: *name == content.selected_profile,
			});
		let rows = [
			Row::Switch {
				label: "Show crosshair",
				is_on: content.is_crosshair_shown,
				command: MenuCommand::ShowCrosshair(!content.is_crosshair_shown),
			},
			Row::Separator,
			Row::Heading("Profile"),
		]
		.into_iter()
		.chain(profiles)
		.chain([
			Row::Separator,
			Row::Switch {
				label: "Start with Windows",
				is_on: content.starts_with_windows,
				command: MenuCommand::StartWithWindows(!content.starts_with_windows),
			},
			Row::Separator,
			Row::Command { label: "Open settings", command: MenuCommand::OpenSettings },
			Row::Command { label: "Exit", command: MenuCommand::Exit },
		]);
		let metrics = self.metrics;
		let padding = metrics.pixels(theme::tray_menu::PADDING);
		let line = metrics.pixels(theme::tray_menu::LINE_WIDTH);
		let (left, right) = (line + padding, self.width() - line - padding);
		let mut top = line + padding;
		rows.map(|row| {
			let height = match row {
				Row::Separator => line + 2 * padding,
				_ => metrics.rems(theme::tray_menu::ROW_HEIGHT),
			};
			let bounds = RECT { left, top, right, bottom: top + height };
			top = bounds.bottom;
			PlacedRow { row, bounds }
		})
		.collect()
	}

	fn width(&self) -> i32 {
		self.metrics.rems(theme::tray_menu::WIDTH)
	}

	fn measure(&self) -> SIZE {
		let frame = self.metrics.pixels(theme::tray_menu::PADDING)
			+ self.metrics.pixels(theme::tray_menu::LINE_WIDTH);
		let bottom = self.rows().last().map_or(0, |placed| placed.bounds.bottom);
		SIZE { cx: self.width(), cy: bottom + frame }
	}

	fn draw(&self) {
		present(self.window, self.position, self.size, |context, pixels| {
			Painter::new(context, self.metrics).paint(self, pixels);
		});
	}
}

impl Drop for TrayMenu {
	fn drop(&mut self) {
		// SAFETY: The window belongs to this thread, and nothing uses it after this.
		unsafe { DestroyWindow(self.window) };
	}
}

impl Row {
	fn command(&self) -> Option<MenuCommand> {
		match self {
			Self::Switch { command, .. } | Self::Command { command, .. } => {
				Some(command.clone())
			},
			Self::Profile { name, .. } => {
				Some(MenuCommand::SelectProfile(name.clone()))
			},
			Self::Heading(_) | Self::Separator => None,
		}
	}
}

#[expect(clippy::cast_possible_truncation, reason = "The lengths of a menu are small.")]
impl Metrics {
	/// At least one pixel, so that no line disappears.
	fn pixels(self, length: gpui::Pixels) -> i32 {
		((f32::from(length) * self.pixel_scale).round() as i32).max(1)
	}

	fn rems(self, length: gpui::Rems) -> i32 {
		(length.0 * self.rem_size).round() as i32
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
