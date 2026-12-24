use deadeye::crosshair::Crosshair;
use deadeye::logging;
use deadeye::render::render_crosshair;
use deadeye::settings::Settings;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
	DefWindowProcW, HWND_TOPMOST, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
	SWP_SHOWWINDOW, SetWindowPos, ShowWindow, WM_DISPLAYCHANGE, WM_DPICHANGED,
	WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
	WS_EX_TRANSPARENT, WS_POPUP,
};
use windows_sys::w;

use super::events::{self, Event};
use super::monitors::find_monitor;
use super::native_window::{create_window, present};

/// The window of the crosshair. Clicks pass through it, and it never takes the focus.
pub struct Overlay {
	window: HWND,
	displayed: Option<Displayed>,
	is_shown: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Displayed {
	crosshair: Crosshair,
	center_x: i32,
	center_y: i32,
	scale_factor: f32,
}

impl Overlay {
	pub fn create() -> Option<Self> {
		let window = create_window(
			w!("DeadeyeOverlay"),
			follow_message,
			WS_POPUP,
			WS_EX_LAYERED
				| WS_EX_TRANSPARENT
				| WS_EX_TOPMOST
				| WS_EX_TOOLWINDOW
				| WS_EX_NOACTIVATE,
		)?;
		Some(Self { window, displayed: None, is_shown: false })
	}

	pub fn is_shown(&self) -> bool {
		self.is_shown
	}

	pub fn show(&mut self, is_shown: bool) {
		self.is_shown = is_shown;
		// SAFETY: The window belongs to this thread and lives as long as the process.
		unsafe {
			if is_shown {
				// Raises it again above the windows that are always on top.
				SetWindowPos(
					self.window,
					HWND_TOPMOST,
					0,
					0,
					0,
					0,
					SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
				);
			} else {
				ShowWindow(self.window, SW_HIDE);
			}
		}
	}

	/// Draws the crosshair once, and only if something changed.
	pub fn follow(&mut self, settings: &Settings, crosshair: &Crosshair) {
		let monitor = find_monitor(settings.monitor.as_deref());
		let bounds = monitor.bounds;
		let wanted = Displayed {
			crosshair: *crosshair,
			center_x: i32::midpoint(bounds.left, bounds.right) + crosshair.offset.x_px,
			center_y: i32::midpoint(bounds.top, bounds.bottom) + crosshair.offset.y_px,
			scale_factor: if settings.follows_windows_scaling {
				monitor.scale_factor
			} else {
				1.0
			},
		};
		if self.displayed == Some(wanted) {
			return;
		}
		let image = render_crosshair(crosshair, wanted.scale_factor);
		let side = i32::try_from(image.side_length).unwrap_or_default();
		let position =
			POINT { x: wanted.center_x - side / 2, y: wanted.center_y - side / 2 };
		let is_drawn =
			present(self.window, position, SIZE { cx: side, cy: side }, |_, pixels| {
				pixels.copy_from_slice(&image.pixels);
			});
		if is_drawn {
			self.displayed = Some(wanted);
		} else {
			logging::write("could not draw the crosshair", &[]);
		}
	}

	pub fn scale_factor(&self) -> f32 {
		self.displayed.map_or(1.0, |displayed| displayed.scale_factor)
	}
}

unsafe extern "system" fn follow_message(
	window: HWND,
	message: u32,
	wparam: WPARAM,
	lparam: LPARAM,
) -> LRESULT {
	if matches!(message, WM_DISPLAYCHANGE | WM_DPICHANGED) {
		events::push(Event::MonitorsChanged);
		return 0;
	}
	// SAFETY: The arguments are those that Windows passed.
	unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
