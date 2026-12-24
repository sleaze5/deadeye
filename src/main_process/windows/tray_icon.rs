use std::ptr;

use deadeye::metadata;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Shell::{
	NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION,
	NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
	GetSystemMetrics, HICON, IMAGE_ICON, LR_SHARED, LoadImageW, SM_CXSMICON,
	SM_CYSMICON,
};
use windows_sys::core::PCWSTR;

use super::native_window::module;

const ICON_ID: u32 = 1;
/// `winresource` in `build.rs` embeds the icon as this resource.
const ICON_RESOURCE: PCWSTR = ptr::without_provenance(1);

/// The window gets `callback_message` for each event of the icon. Returns `false` when
/// Windows refuses the icon.
pub fn add_icon(window: HWND, callback_message: u32) -> bool {
	let mut icon = NOTIFYICONDATAW {
		uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
		uCallbackMessage: callback_message,
		hIcon: load_icon(),
		..icon_of(window)
	};
	let length_before_terminator = icon.szTip.len() - 1;
	for (target, unit) in icon.szTip[..length_before_terminator]
		.iter_mut()
		.zip(metadata::DISPLAY_NAME.encode_utf16())
	{
		*target = unit;
	}
	icon.Anonymous.uVersion = NOTIFYICON_VERSION_4;
	// SAFETY: The icon data outlives both calls.
	unsafe {
		Shell_NotifyIconW(NIM_ADD, &raw const icon) != 0
			&& Shell_NotifyIconW(NIM_SETVERSION, &raw const icon) != 0
	}
}

/// Without it, a dead icon would stay until the pointer moves over it.
pub fn remove_icon(window: HWND) {
	let icon = icon_of(window);
	// SAFETY: The icon data outlives the call.
	unsafe { Shell_NotifyIconW(NIM_DELETE, &raw const icon) };
}

fn icon_of(window: HWND) -> NOTIFYICONDATAW {
	NOTIFYICONDATAW {
		cbSize: u32::try_from(size_of::<NOTIFYICONDATAW>()).unwrap_or_default(),
		hWnd: window,
		uID: ICON_ID,
		..NOTIFYICONDATAW::default()
	}
}

fn load_icon() -> HICON {
	// SAFETY: The resource is in the executable, and a shared icon is never freed.
	unsafe {
		LoadImageW(
			module(),
			ICON_RESOURCE,
			IMAGE_ICON,
			GetSystemMetrics(SM_CXSMICON),
			GetSystemMetrics(SM_CYSMICON),
			LR_SHARED,
		)
	}
}
