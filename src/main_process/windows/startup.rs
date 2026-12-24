use std::env;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use deadeye::{logging, metadata};
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR};
use windows_sys::Win32::System::Registry::{
	HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
	RegSetKeyValueW,
};
use windows_sys::core::PCWSTR;
use windows_sys::w;

use super::native_window::to_utf16;

const RUN_KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const BYTES_PER_UNIT: usize = size_of::<u16>();

/// The Run value is the only record of the setting.
pub fn starts_with_windows() -> bool {
	read_run_command().is_some()
}

pub fn set_start_with_windows(is_on: bool) -> Result<(), String> {
	let code = if is_on {
		run_command()
			.map_or(ERROR_FILE_NOT_FOUND, |command| write_run_command(&command))
	} else {
		let name = to_utf16(metadata::NAME);
		// SAFETY: Both strings live during the call.
		unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, name.as_ptr()) }
	};
	let is_deleted_already = !is_on && code == ERROR_FILE_NOT_FOUND;
	if code == ERROR_SUCCESS || is_deleted_already {
		return Ok(());
	}
	logging::write("could not change the startup", &[("code", &code)]);
	let action = if is_on { "turn on" } else { "turn off" };
	Err(format!("Could not {action} Start with Windows. Try again."))
}

pub fn follow_moved_executable() {
	if let (Some(saved), Some(current)) = (read_run_command(), run_command())
		&& saved != current
	{
		// A failure keeps the old value, which Windows skips when the file is gone.
		let _ = write_run_command(&current);
	}
}

/// The quoted path of the executable, without a terminator.
fn run_command() -> Option<Vec<u16>> {
	let executable = env::current_exe().ok()?;
	let quote = || OsStr::new("\"").encode_wide();
	Some(quote().chain(executable.as_os_str().encode_wide()).chain(quote()).collect())
}

fn write_run_command(command: &[u16]) -> WIN32_ERROR {
	let name = to_utf16(metadata::NAME);
	let data: Vec<u16> = command.iter().copied().chain([0]).collect();
	let byte_count = u32::try_from(data.len() * BYTES_PER_UNIT).unwrap_or(u32::MAX);
	// SAFETY: `data` and both strings outlive the call, and `byte_count` is its size.
	unsafe {
		RegSetKeyValueW(
			HKEY_CURRENT_USER,
			RUN_KEY,
			name.as_ptr(),
			REG_SZ,
			data.as_ptr().cast(),
			byte_count,
		)
	}
}

fn read_run_command() -> Option<Vec<u16>> {
	let name = to_utf16(metadata::NAME);
	let mut byte_count = 0;
	let mut data = Vec::new();
	// The first call reads only the size.
	for _ in 0..2 {
		data.resize((byte_count as usize).div_ceil(BYTES_PER_UNIT), 0_u16);
		let target =
			if data.is_empty() { std::ptr::null_mut() } else { data.as_mut_ptr() };
		// SAFETY: `target` is null or holds `byte_count` bytes, and every pointer
		// outlives the call.
		let code = unsafe {
			RegGetValueW(
				HKEY_CURRENT_USER,
				RUN_KEY,
				name.as_ptr(),
				RRF_RT_REG_SZ,
				std::ptr::null_mut(),
				target.cast(),
				&raw mut byte_count,
			)
		};
		if code != ERROR_SUCCESS {
			return None;
		}
	}
	let length_without_terminator =
		(byte_count as usize / BYTES_PER_UNIT).saturating_sub(1);
	data.truncate(length_without_terminator);
	Some(data)
}
