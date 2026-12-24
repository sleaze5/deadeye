use gpui::{FontWeight, Pixels, Rems, Rgba, px, rgb};

/// The text size of Windows changes the rem, and every length in rems follows it.
pub const BASE_TEXT_SIZE: f32 = 16.0;

pub const FONT: &str = "Onest";
pub const WEIGHT_TEXT: FontWeight = FontWeight::MEDIUM;
pub const WEIGHT_STRONG: FontWeight = FontWeight::SEMIBOLD;
pub const WEIGHT_TITLE: FontWeight = FontWeight::BOLD;
pub const TEXT_SMALL: Rems = Rems(0.8125);
pub const TEXT_BODY: Rems = Rems(0.9375);
pub const TEXT_HEADING: Rems = Rems(1.125);
pub const TEXT_TITLE: Rems = Rems(1.875);
pub const LINE_HEIGHT: f32 = 1.3;

pub const RADIUS_LARGE: Rems = Rems(1.625);
pub const RADIUS: Rems = Rems(1.0);
pub const RADIUS_SMALL: Rems = Rems(0.625);

pub const RAIL_WIDTH: Rems = Rems(6.0);
pub const INSPECTOR_WIDTH: Rems = Rems(23.25);
pub const INSPECTOR_PADDING: Rems = Rems(1.5);
/// The space between the stage and the edge of the window.
pub const STAGE_MARGIN: Rems = Rems(1.0);
pub const STAGE_PADDING: Rems = Rems(1.25);
/// Keeps a useful stage between the rail and the inspector.
pub const WIDE_LAYOUT_MIN_WIDTH: Rems = Rems(53.0);
/// The share of the window height that the stage takes above the inspector.
pub const NARROW_STAGE_SHARE: f32 = 0.42;

pub const TILE_SIZE: Rems = Rems(3.75);
pub const TILE_RADIUS: Rems = Rems(1.25);
pub const TILE_PICTURE_SIZE: Rems = Rems(2.75);
pub const TILE_GAP: Rems = Rems(0.75);
pub const CONTROL_HEIGHT: Rems = Rems(2.5);
pub const LARGE_CONTROL_HEIGHT: Rems = Rems(3.0);
pub const FOLD_HEIGHT: Rems = Rems(3.25);
pub const CAPTION_BUTTON_WIDTH: Rems = Rems(2.5);
pub const CAPTION_BUTTON_HEIGHT: Rems = Rems(2.0);
pub const LABEL_WIDTH: Rems = Rems(4.75);
pub const VALUE_WIDTH: Rems = Rems(4.75);
pub const COLOR_VALUE_WIDTH: Rems = Rems(6.5);
pub const ICON_SIZE: Rems = Rems(1.125);
pub const LARGE_ICON_SIZE: Rems = Rems(1.375);

pub const SWITCH_WIDTH: Rems = Rems(3.125);
pub const SWITCH_HEIGHT: Rems = Rems(1.875);
pub const SWITCH_THUMB_SIZE: Rems = Rems(1.375);
pub const SLIDER_HEIGHT: Rems = Rems(1.5);
pub const SLIDER_TRACK_HEIGHT: Rems = Rems(0.625);
pub const SLIDER_THUMB_SIZE: Rems = Rems(1.5);
pub const SWATCH_SIZE: Rems = Rems(2.375);
pub const SMALL_SWATCH_SIZE: Rems = Rems(1.0);
pub const BACKGROUND_SWATCH_SIZE: Rems = Rems(2.25);
pub const BACKGROUND_BAR_HEIGHT: Rems = Rems(3.5);
pub const COLOR_AREA_HEIGHT: Rems = Rems(9.0);
pub const COLOR_MARK_SIZE: Rems = Rems(1.125);

pub const MENU_MARGIN: Pixels = px(8.0);
pub const MENU_MIN_WIDTH: Rems = Rems(13.0);
pub const MENU_MAX_WIDTH: Rems = Rems(24.0);
pub const MENU_MAX_HEIGHT: Rems = Rems(21.25);
pub const MENU_ROW_HEIGHT: Rems = Rems(2.5);
pub const TOOLTIP_MAX_WIDTH: Rems = Rems(20.0);
pub const SCROLL_INDICATOR_WIDTH: Pixels = px(6.0);
pub const RING_WIDTH: Pixels = px(3.0);
pub const RING_GAP: Pixels = px(3.0);
pub const INACTIVE_OPACITY: f32 = 0.45;

pub fn window_background() -> Rgba {
	rgb(0x21_1f_25)
}

/// The stage, a tile, and a folded section.
pub fn surface() -> Rgba {
	rgb(0x2c_29_31)
}

/// A button on every surface, and the track of a slider.
pub fn control() -> Rgba {
	rgb(0x39_35_40)
}

pub fn control_hover() -> Rgba {
	rgb(0x4a_45_53)
}

pub fn control_pressed() -> Rgba {
	rgb(0x56_50_60)
}

pub fn text() -> Rgba {
	rgb(0xf7_f3_f9)
}

/// Has a contrast of 4.5:1 on every surface but `control_hover`.
pub fn text_muted() -> Rgba {
	rgb(0xb3_ab_bc)
}

pub fn accent() -> Rgba {
	rgb(0xff_6b_ae)
}

pub fn accent_hover() -> Rgba {
	rgb(0xff_85_bd)
}

/// The surface of a selected part.
pub fn accent_surface() -> Rgba {
	rgb(0x5b_2f_47)
}

pub fn accent_surface_hover() -> Rgba {
	rgb(0x6e_3a_56)
}

/// White text on the accent would only have a contrast of 2.7:1.
pub fn text_on_accent() -> Rgba {
	rgb(0x21_1f_25)
}

pub fn thumb() -> Rgba {
	rgb(0xff_ff_ff)
}

pub fn warning() -> Rgba {
	rgb(0xff_c2_70)
}

pub fn warning_surface() -> Rgba {
	rgb(0x46_38_2a)
}

pub fn close_hover() -> Rgba {
	rgb(0xc4_2b_1c)
}

/// The backgrounds behind the crosshair, from a night scene to grass.
pub mod stage {
	use deadeye::settings::PreviewBackground;
	use gpui::{Rgba, rgb};

	pub fn background(background: PreviewBackground) -> Rgba {
		match background {
			PreviewBackground::Dark => super::surface(),
			PreviewBackground::Light => rgb(0xf4_f1_ec),
			PreviewBackground::Sky => rgb(0x8c_b9_de),
			PreviewBackground::Sand => rgb(0xc9_a8_73),
			PreviewBackground::Grass => rgb(0x54_70_40),
		}
	}

	/// Has a contrast of 4.5:1 on its background.
	pub fn text(background: PreviewBackground) -> Rgba {
		match background {
			PreviewBackground::Dark | PreviewBackground::Grass => super::text(),
			PreviewBackground::Light
			| PreviewBackground::Sky
			| PreviewBackground::Sand => super::text_on_accent(),
		}
	}
}

#[cfg(windows)]
pub mod tray_menu {
	use gpui::Rems;

	pub const WIDTH: Rems = Rems(17.0);
	pub const RADIUS: Rems = Rems(1.25);
	pub const PADDING: Rems = Rems(0.75);
	pub const ROW_HEIGHT: Rems = Rems(2.75);
	pub const ROW_PADDING: Rems = Rems(0.625);
	pub const ROW_RADIUS: Rems = Rems(0.75);
	pub const TILE_HEIGHT: Rems = Rems(6.375);
	pub const TILE_RADIUS: Rems = Rems(1.125);
	pub const TILE_GAP: Rems = Rems(0.5);
	pub const TILE_LABEL_HEIGHT: Rems = Rems(2.25);
	pub const PICTURE_SIZE: Rems = Rems(3.75);
}
