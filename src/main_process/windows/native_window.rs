use std::ptr;

use deadeye::metadata;
use windows_sys::Win32::Foundation::{
	HINSTANCE, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
	AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
	CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject,
	GdiFlush, HDC, SelectObject,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
	CreateWindowExW, IDC_ARROW, LoadCursorW, MB_ICONERROR, MessageBoxW, RegisterClassW,
	ULW_ALPHA, UpdateLayeredWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW,
};
use windows_sys::core::PCWSTR;

pub type WindowProcedure =
	unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

pub fn to_utf16(text: &str) -> Vec<u16> {
	text.encode_utf16().chain([0]).collect()
}

pub fn module() -> HINSTANCE {
	// SAFETY: A null name means the executable of this process.
	unsafe { GetModuleHandleW(ptr::null()) }
}

/// Creates an empty and hidden window. Returns `None` when Windows refuses it.
pub fn create_window(
	class_name: PCWSTR,
	procedure: WindowProcedure,
	style: WINDOW_STYLE,
	extended_style: WINDOW_EX_STYLE,
) -> Option<HWND> {
	let title = to_utf16(metadata::DISPLAY_NAME);
	// SAFETY: The class and the procedure live as long as the process. A second
	// registration of the same class only fails.
	let window = unsafe {
		let class = WNDCLASSW {
			lpfnWndProc: Some(procedure),
			hInstance: module(),
			hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
			lpszClassName: class_name,
			..WNDCLASSW::default()
		};
		RegisterClassW(&raw const class);
		CreateWindowExW(
			extended_style,
			class_name,
			title.as_ptr(),
			style,
			0,
			0,
			0,
			0,
			ptr::null_mut(),
			ptr::null_mut(),
			module(),
			ptr::null(),
		)
	};
	(!window.is_null()).then_some(window)
}

pub fn show_error(message: &str) {
	let (message, title) = (to_utf16(message), to_utf16(metadata::DISPLAY_NAME));
	// SAFETY: Both strings live during the call.
	unsafe {
		MessageBoxW(ptr::null_mut(), message.as_ptr(), title.as_ptr(), MB_ICONERROR);
	}
}

/// Draws a picture and hands it to a layered window. Windows keeps a copy, so nothing
/// draws again until the next call.
pub fn present(
	window: HWND,
	position: POINT,
	size: SIZE,
	draw: impl FnOnce(HDC, &mut [u32]),
) -> bool {
	let information = BITMAPINFO {
		bmiHeader: BITMAPINFOHEADER {
			biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or_default(),
			biWidth: size.cx,
			// A negative height puts the first row at the top.
			biHeight: -size.cy,
			biPlanes: 1,
			biBitCount: 32,
			biCompression: BI_RGB,
			..BITMAPINFOHEADER::default()
		},
		..BITMAPINFO::default()
	};
	let blend = BLENDFUNCTION {
		BlendOp: u8::try_from(AC_SRC_OVER).unwrap_or_default(),
		BlendFlags: 0,
		SourceConstantAlpha: u8::MAX,
		AlphaFormat: u8::try_from(AC_SRC_ALPHA).unwrap_or_default(),
	};
	let pixel_count =
		usize::try_from(i64::from(size.cx) * i64::from(size.cy)).unwrap_or_default();
	// SAFETY: The bitmap holds `pixel_count` pixels of 32 bits. It outlives the slice
	// and the device context that uses it, and both are freed once.
	unsafe {
		let context = CreateCompatibleDC(ptr::null_mut());
		let mut bits = ptr::null_mut();
		let bitmap = CreateDIBSection(
			context,
			&raw const information,
			DIB_RGB_COLORS,
			&raw mut bits,
			ptr::null_mut(),
			0,
		);
		if bitmap.is_null() || bits.is_null() {
			DeleteDC(context);
			return false;
		}
		let previous = SelectObject(context, bitmap);
		draw(context, std::slice::from_raw_parts_mut(bits.cast(), pixel_count));
		GdiFlush();
		let source = POINT::default();
		let is_shown = UpdateLayeredWindow(
			window,
			ptr::null_mut(),
			&raw const position,
			&raw const size,
			context,
			&raw const source,
			0,
			&raw const blend,
			ULW_ALPHA,
		) != 0;
		SelectObject(context, previous);
		DeleteObject(bitmap);
		DeleteDC(context);
		is_shown
	}
}
