use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

pub const REGULAR_FONT: &[u8] = include_bytes!("../../assets/fonts/Geist-Regular.ttf");
pub const MEDIUM_FONT: &[u8] = include_bytes!("../../assets/fonts/Geist-Medium.ttf");

macro_rules! icons {
	($($name:ident = $file:literal,)*) => {
		#[derive(Clone, Copy)]
		pub enum Icon {
			$($name,)*
		}

		impl Icon {
			pub fn path(self) -> &'static str {
				match self {
					$(Self::$name => $file,)*
				}
			}
		}

		const ICONS: &[(&str, &[u8])] = &[
			$(($file, include_bytes!(concat!("../../assets/icons/", $file))),)*
		];
	};
}

icons! {
	Add = "plus.svg",
	Bar = "bar.svg",
	BarAngled = "bar-angled.svg",
	Bars = "bars.svg",
	BarsAngled = "bars-angled.svg",
	ChevronDown = "chevron-down.svg",
	Close = "x.svg",
	Maximize = "square.svg",
	Minimize = "minus.svg",
	More = "ellipsis.svg",
	Redo = "redo-2.svg",
	Reset = "rotate-ccw.svg",
	Restore = "copy.svg",
	RoundedCorner = "corner-rounded.svg",
	SharpCorner = "corner-sharp.svg",
	Undo = "undo-2.svg",
	Warning = "triangle-alert.svg",
}

/// The icons, which GPUI finds by the name of their file.
pub struct Assets;

impl AssetSource for Assets {
	fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
		let icon = ICONS.iter().find(|(file, _)| *file == path);
		Ok(icon.map(|(_, svg)| Cow::Borrowed(*svg)))
	}

	fn list(&self, _: &str) -> Result<Vec<SharedString>> {
		Ok(ICONS.iter().map(|(file, _)| (*file).into()).collect())
	}
}
