use gpui::{Pixels, Rems, Rgba, px, rgb, rgba};

pub const TITLE_BAR_HEIGHT: Pixels = px(32.0);
pub const TITLE_BAR_CONTROL_INSET: Pixels = px(4.0);
pub const CAPTION_BUTTON_WIDTH: Pixels = px(46.0);
pub const CAPTION_GLYPH_SIZE: Pixels = px(10.0);
pub const BASE_TEXT_SIZE: f32 = 16.0;
pub const RADIUS: Pixels = px(2.0);
pub const LINE_HEIGHT: f32 = 1.35;
pub const CONTROL_HEIGHT: Rems = Rems(1.5);
pub const SEGMENT_HEIGHT: Rems = Rems(1.375);
pub const PANEL_PADDING: Pixels = px(12.0);
pub const CONTENT_PADDING: Rems = Rems(0.75);
pub const PANEL_HEADER_HEIGHT: Rems = Rems(2.125);
pub const MENU_MARGIN: Pixels = px(8.0);
pub const MENU_MIN_WIDTH: Rems = Rems(14.0);
pub const MENU_MAX_WIDTH: Rems = Rems(30.0);
pub const MENU_MAX_HEIGHT: Rems = Rems(21.25);
pub const TOOLTIP_MAX_WIDTH: Rems = Rems(24.0);
pub const PROFILE_WIDTH: Rems = Rems(14.0);
pub const PREVIEW_WIDTH: Rems = Rems(19.0);
pub const PREVIEW_HEIGHT: Rems = Rems(17.0);
// Fits the preview next to one column of cards.
pub const TWO_COLUMN_MIN_WIDTH: Rems = Rems(42.0);
// Fits the preview next to two columns of cards.
pub const THREE_COLUMN_MIN_WIDTH: Rems = Rems(64.0);
pub const LABEL_WIDTH: Rems = Rems(5.5);
pub const SHORTCUT_WIDTH: Rems = Rems(9.5);
pub const VALUE_FIELD_WIDTH: Rems = Rems(4.5);
pub const COLOR_FIELD_WIDTH: Rems = Rems(5.75);
pub const SWATCH_WIDTH: Rems = Rems(2.5);
pub const PRESET_SIZE: Rems = Rems(1.25);
pub const COLOR_AREA_HEIGHT: Rems = Rems(7.0);
pub const HUE_STRIP_HEIGHT: Rems = Rems(0.875);
pub const COLOR_MARK_SIZE: Pixels = px(12.0);
pub const HUE_MARK_WIDTH: Pixels = px(6.0);
pub const INACTIVE_OPACITY: f32 = 0.4;
pub const ICON_SIZE: Rems = Rems(0.875);
pub const STATUS_DOT_SIZE: Pixels = px(6.0);
pub const BADGE_PADDING_Y: Pixels = px(2.0);
pub const SLIDER_TRACK_HEIGHT: Pixels = px(3.0);
pub const SLIDER_THUMB_WIDTH: Pixels = px(6.0);
pub const SLIDER_THUMB_HEIGHT: Pixels = px(14.0);
pub const SCROLL_INDICATOR_WIDTH: Pixels = px(4.0);
pub const SWITCH_WIDTH: Pixels = px(28.0);
pub const SWITCH_HEIGHT: Pixels = px(14.0);
pub const SWITCH_PADDING: Pixels = px(2.0);
pub const SWITCH_THUMB_WIDTH: Pixels = px(10.0);
pub const SWITCH_THUMB_HEIGHT: Pixels = px(8.0);
// Every Windows version has Consolas.
pub const MONOSPACE_FONT: &str = "Consolas";

pub fn window_background() -> Rgba {
	rgb(0x0f_10_12)
}

pub fn chrome() -> Rgba {
	rgb(0x0b_0c_0e)
}

pub fn surface() -> Rgba {
	rgb(0x16_17_1a)
}

pub fn panel_header() -> Rgba {
	rgb(0x1d_1f_24)
}

pub fn inset() -> Rgba {
	rgb(0x12_13_17)
}

pub fn overlay() -> Rgba {
	rgb(0x1c_1e_22)
}

pub fn control() -> Rgba {
	rgb(0x1a_1c_20)
}

pub fn hover() -> Rgba {
	rgb(0x24_26_2b)
}

pub fn selected() -> Rgba {
	rgb(0x2a_2d_33)
}

pub fn border() -> Rgba {
	rgb(0x2a_2d_33)
}

pub fn border_strong() -> Rgba {
	rgb(0x3a_3e_45)
}

// Has a contrast of 3:1 on every background.
pub fn control_border() -> Rgba {
	rgb(0x6a_70_7a)
}

pub fn focus_border() -> Rgba {
	rgb(0xb8_e0_c6)
}

pub fn text() -> Rgba {
	rgb(0xe6_e8_eb)
}

pub fn text_muted() -> Rgba {
	rgb(0x9a_a0_a8)
}

// Has a contrast of 4.5:1 on every background but `selected`.
pub fn text_faint() -> Rgba {
	rgb(0x8a_90_99)
}

pub fn accent() -> Rgba {
	rgb(0x6c_b4_8a)
}

pub fn accent_fill() -> Rgba {
	rgb(0x2f_55_40)
}

pub fn accent_tint() -> Rgba {
	rgba(0x6c_b4_8a_24)
}

pub fn warning() -> Rgba {
	rgb(0xe0_a4_5d)
}

pub fn warning_tint() -> Rgba {
	rgba(0xe0_a4_5d_1f)
}

pub fn close_hover() -> Rgba {
	rgb(0xc4_2b_1c)
}

/// About as dark as a night scene of a game.
pub fn preview_dark() -> Rgba {
	rgb(0x20_24_28)
}

/// About as light as snow or sky in a game.
pub fn preview_light() -> Rgba {
	rgb(0xd8_de_e4)
}

#[cfg(windows)]
pub mod tray_menu {
	use gpui::{Pixels, Rems, px};

	pub const WIDTH: Rems = Rems(15.0);
	pub const PADDING: Pixels = px(4.0);
	pub const ROW_HEIGHT: Rems = Rems(1.75);
	pub const ROW_PADDING: Rems = Rems(0.5);
	/// The extra small size of the text in the settings window.
	pub const TEXT_SIZE: Rems = Rems(0.75);
	pub const LINE_WIDTH: Pixels = px(1.0);
}
