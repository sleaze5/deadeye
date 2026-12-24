/// The text size of the accessibility settings of Windows.
#[cfg(windows)]
pub fn text_scale_factor() -> f32 {
	use windows_sys::Win32::Foundation::ERROR_SUCCESS;
	use windows_sys::Win32::System::Registry::{
		HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW,
	};
	use windows_sys::w;

	const RANGE_PERCENT: std::ops::RangeInclusive<u32> = 100..=225;

	let mut percentage = 0_u32;
	let mut byte_count = u32::BITS / u8::BITS;
	// SAFETY: The value fits the 32 bits of `percentage`, which outlives the call.
	let code = unsafe {
		RegGetValueW(
			HKEY_CURRENT_USER,
			w!(r"Software\Microsoft\Accessibility"),
			w!("TextScaleFactor"),
			RRF_RT_REG_DWORD,
			std::ptr::null_mut(),
			(&raw mut percentage).cast(),
			&raw mut byte_count,
		)
	};
	// Windows creates the value when the user first changes the text size.
	if code == ERROR_SUCCESS && RANGE_PERCENT.contains(&percentage) {
		percentage as f32 / 100.0
	} else {
		1.0
	}
}

#[cfg(not(windows))]
pub fn text_scale_factor() -> f32 {
	1.0
}
