use std::ptr;

use deadeye::messages::Monitor;
use windows_sys::Win32::Foundation::{LPARAM, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
	EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
	MONITORINFOEXW, MonitorFromPoint,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::core::BOOL;

const DEFAULT_DPI: f32 = 96.0;
const DEVICE_PREFIX: &str = r"\\.\DISPLAY";
/// The flag of `MONITORINFO`, which `windows-sys` lacks.
const MONITORINFOF_PRIMARY: u32 = 1;

#[derive(Clone, Copy)]
pub struct MonitorArea {
	pub bounds: RECT,
	/// Without the taskbar.
	pub work_area: RECT,
	pub scale_factor: f32,
}

pub fn list_monitors() -> Vec<Monitor> {
	let mut monitors: Vec<Monitor> = monitor_handles()
		.into_iter()
		.filter_map(|handle| {
			let information = information_of(handle)?;
			let bounds = information.monitorInfo.rcMonitor;
			let device_name = device_name_of(&information);
			let number =
				device_name.strip_prefix(DEVICE_PREFIX).unwrap_or(&device_name);
			Some(Monitor {
				display_name: format!("Monitor {number}"),
				width_px: bounds.right - bounds.left,
				height_px: bounds.bottom - bounds.top,
				is_primary: is_primary(&information),
				device_name,
			})
		})
		.collect();
	monitors.sort_by(|first, second| first.device_name.cmp(&second.device_name));
	monitors
}

/// Falls back to the primary monitor while the monitor is not connected.
pub fn find_monitor(device_name: Option<&str>) -> MonitorArea {
	let handles = monitor_handles();
	let find = |is_match: &dyn Fn(&MONITORINFOEXW) -> bool| {
		handles
			.iter()
			.copied()
			.find(|handle| information_of(*handle).as_ref().is_some_and(is_match))
	};
	let handle = device_name
		.and_then(|name| find(&|information| device_name_of(information) == name))
		.or_else(|| find(&is_primary));
	area_of(handle.unwrap_or_else(|| nearest_monitor(POINT::default())))
}

pub fn monitor_at(position: POINT) -> MonitorArea {
	area_of(nearest_monitor(position))
}

fn nearest_monitor(position: POINT) -> HMONITOR {
	// SAFETY: The arguments are plain values.
	unsafe { MonitorFromPoint(position, MONITOR_DEFAULTTONEAREST) }
}

fn area_of(handle: HMONITOR) -> MonitorArea {
	let information = information_of(handle).unwrap_or_default();
	let (mut horizontal_dpi, mut vertical_dpi) = (0, 0);
	// SAFETY: Both numbers outlive the call, and a stale handle only fails.
	let result = unsafe {
		GetDpiForMonitor(
			handle,
			MDT_EFFECTIVE_DPI,
			&raw mut horizontal_dpi,
			&raw mut vertical_dpi,
		)
	};
	MonitorArea {
		bounds: information.monitorInfo.rcMonitor,
		work_area: information.monitorInfo.rcWork,
		scale_factor: if result == 0 {
			horizontal_dpi as f32 / DEFAULT_DPI
		} else {
			1.0
		},
	}
}

fn monitor_handles() -> Vec<HMONITOR> {
	unsafe extern "system" fn collect(
		handle: HMONITOR,
		_: HDC,
		_: *mut RECT,
		handles: LPARAM,
	) -> BOOL {
		// SAFETY: `EnumDisplayMonitors` passes on the pointer to the vector below,
		// which nothing else uses during the call.
		let handles = unsafe {
			&mut *ptr::with_exposed_provenance_mut::<Vec<HMONITOR>>(
				handles.cast_unsigned(),
			)
		};
		handles.push(handle);
		1
	}
	let mut handles: Vec<HMONITOR> = Vec::new();
	// SAFETY: The vector outlives the call, which runs `collect` before it returns.
	unsafe {
		EnumDisplayMonitors(
			ptr::null_mut(),
			ptr::null(),
			Some(collect),
			(&raw mut handles).expose_provenance().cast_signed(),
		);
	}
	handles
}

fn information_of(handle: HMONITOR) -> Option<MONITORINFOEXW> {
	let mut information = MONITORINFOEXW::default();
	information.monitorInfo.cbSize =
		u32::try_from(size_of::<MONITORINFOEXW>()).unwrap_or_default();
	// SAFETY: The structure has the size that it states and outlives the call.
	let is_read =
		unsafe { GetMonitorInfoW(handle, (&raw mut information).cast()) } != 0;
	is_read.then_some(information)
}

fn is_primary(information: &MONITORINFOEXW) -> bool {
	information.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0
}

fn device_name_of(information: &MONITORINFOEXW) -> String {
	let units = &information.szDevice;
	let length = units.iter().position(|unit| *unit == 0).unwrap_or(units.len());
	String::from_utf16_lossy(&units[..length])
}
