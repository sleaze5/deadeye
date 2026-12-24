use std::time::Duration;
use std::{ptr, thread};

use deadeye::metadata;
use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
	AllowSetForegroundWindow, FindWindowW, GetWindowThreadProcessId, PostMessageW,
};

use super::native_window::to_utf16;
use super::{MAIN_CLASS_NAME, OPEN_MESSAGE};

/// A starting instance has no window yet.
const FIND_ATTEMPTS: u32 = 20;
const FIND_INTERVAL: Duration = Duration::from_millis(100);

/// Opens the settings of the running instance. Returns `false` when this is the only
/// instance, which it stays until it exits.
pub fn open_running_instance() -> bool {
	let name = to_utf16(&format!("Local\\{}", metadata::IDENTIFIER));
	// SAFETY: The name is a valid string. Windows closes the handle with the process.
	let is_running = unsafe {
		!CreateMutexW(ptr::null(), 0, name.as_ptr()).is_null()
			&& GetLastError() == ERROR_ALREADY_EXISTS
	};
	if !is_running {
		return false;
	}
	for _ in 0..FIND_ATTEMPTS {
		// SAFETY: The class name is valid, and a closed window only fails.
		unsafe {
			let window = FindWindowW(MAIN_CLASS_NAME, ptr::null());
			if !window.is_null() {
				let mut process_id = 0;
				GetWindowThreadProcessId(window, &raw mut process_id);
				// Without the foreground right, the window only flashes in the taskbar.
				AllowSetForegroundWindow(process_id);
				PostMessageW(window, OPEN_MESSAGE, 0, 0);
				break;
			}
		}
		thread::sleep(FIND_INTERVAL);
	}
	true
}
