use deadeye::crosshair::Color;
use gpui::{FontWeight, Pixels, Rems, Rgba, px, rgb, rgba};

/// The text size of Windows changes the rem, and every length in rems follows it.
pub const BASE_TEXT_SIZE: f32 = 16.0;

/// A length in pixels at a text size and a scaling of 100%.
const fn at_full_size(length: f32) -> Rems {
	Rems(length / BASE_TEXT_SIZE)
}

pub const FONT: &str = "Geist";
pub const WEIGHT_TEXT: FontWeight = FontWeight::NORMAL;
pub const WEIGHT_STRONG: FontWeight = FontWeight::MEDIUM;
/// The numbers of the rulers.
pub const TEXT_TINY: Rems = at_full_size(11.0);
pub const TEXT_SMALL: Rems = at_full_size(12.0);
pub const TEXT_BODY: Rems = at_full_size(13.0);
pub const LINE_HEIGHT: f32 = 1.35;

pub const RADIUS: Rems = at_full_size(3.0);
pub const RADIUS_SMALL: Rems = at_full_size(2.0);
pub const RADIUS_MENU: Rems = at_full_size(5.0);

pub const TITLE_BAR_HEIGHT: Rems = at_full_size(38.0);
pub const PROFILE_PANE_WIDTH: Rems = at_full_size(232.0);
pub const PROPERTY_PANE_MIN_WIDTH: Rems = at_full_size(312.0);
pub const PROPERTY_PANE_MAX_WIDTH: Rems = at_full_size(460.0);
/// Keeps a useful viewport between the panes.
pub const WIDE_LAYOUT_MIN_WIDTH: Rems = at_full_size(840.0);
/// The share of the window height that the viewport takes above the properties.
pub const NARROW_VIEWPORT_SHARE: f32 = 0.4;
pub const PANE_PADDING: Rems = at_full_size(14.0);
pub const PANE_HEADER_HEIGHT: Rems = at_full_size(38.0);
pub const PANE_ROW_HEIGHT: Rems = at_full_size(32.0);
pub const PANE_BUTTON_HEIGHT: Rems = at_full_size(34.0);
pub const PROFILE_ROW_HEIGHT: Rems = at_full_size(36.0);
pub const PROFILE_PICTURE_SIZE: Rems = at_full_size(26.0);
pub const PROFILE_PICTURE_WIDTH: Rems = at_full_size(48.0);
/// Centers the button of the profile menu in its row.
pub const PROFILE_MENU_TOP: Rems = at_full_size(5.0);
pub const PROFILE_MENU_SPACE: Rems = at_full_size(36.0);
pub const KEYS_PADDING: Rems = at_full_size(8.0);
pub const STATUS_STRIP_HEIGHT: Rems = at_full_size(32.0);
pub const ZOOM_STATUS_MIN_WIDTH: Rems = at_full_size(400.0);
pub const MONITOR_STATUS_MIN_WIDTH: Rems = at_full_size(620.0);
/// The ruler at the left, which has space for "-128".
pub const RULER_WIDTH: Rems = at_full_size(34.0);
pub const RULER_HEIGHT: Rems = at_full_size(24.0);

pub const SECTION_HEADER_HEIGHT: Rems = at_full_size(32.0);
/// The space between two properties.
pub const PROPERTY_GAP: Rems = at_full_size(5.0);
pub const CONTROL_HEIGHT: Rems = at_full_size(26.0);
pub const ICON_BUTTON_SIZE: Rems = at_full_size(26.0);
pub const CAPTION_BUTTON_WIDTH: Rems = at_full_size(46.0);
pub const LABEL_WIDTH: Rems = at_full_size(86.0);
pub const RESET_SIZE: Rems = at_full_size(24.0);
pub const FIELD_HANDLE_WIDTH: Pixels = px(2.0);
pub const CARET_WIDTH: Pixels = px(1.0);
pub const ICON_SIZE: Rems = at_full_size(16.0);
pub const SMALL_ICON_SIZE: Rems = at_full_size(13.0);
pub const SWATCH_SIZE: Rems = at_full_size(18.0);

pub const COLOR_AREA_HEIGHT: Rems = at_full_size(112.0);
pub const COLOR_MARK_SIZE: Rems = at_full_size(12.0);
pub const HUE_STRIP_HEIGHT: Rems = at_full_size(14.0);
pub const HUE_MARK_WIDTH: Rems = at_full_size(6.0);

pub const SWITCH_WIDTH: Rems = at_full_size(26.0);
pub const SWITCH_HEIGHT: Rems = at_full_size(14.0);
pub const SWITCH_BLOCK_WIDTH: Rems = at_full_size(10.0);
pub const SWITCH_INSET: Rems = at_full_size(2.0);

/// The bar at the left edge of the selected row.
pub const SELECTION_BAR_WIDTH: Pixels = px(2.0);
pub const FOCUS_RING_WIDTH: Pixels = px(2.0);
pub const MENU_MARGIN: Pixels = px(8.0);
pub const MENU_MIN_WIDTH: Rems = at_full_size(180.0);
pub const MENU_MAX_WIDTH: Rems = at_full_size(360.0);
pub const MENU_MAX_HEIGHT: Rems = at_full_size(340.0);
pub const MENU_ROW_HEIGHT: Rems = at_full_size(30.0);
pub const TOOLTIP_MAX_WIDTH: Rems = at_full_size(300.0);
pub const SCROLL_INDICATOR_WIDTH: Pixels = px(4.0);
pub const INACTIVE_OPACITY: f32 = 0.4;

pub fn window_background() -> Rgba {
	rgb(0x0a_0a_0a)
}

/// The line between two parts of the window.
pub fn separator() -> Rgba {
	rgb(0x1f_1f_1f)
}

/// A row or a button under the pointer.
pub fn row_hover() -> Rgba {
	rgb(0x14_14_14)
}

pub fn row_selected() -> Rgba {
	rgb(0x1b_1b_1b)
}

pub fn row_pressed() -> Rgba {
	rgb(0x26_26_26)
}

pub fn field() -> Rgba {
	rgb(0x14_14_14)
}

pub fn field_border() -> Rgba {
	rgb(0x2a_2a_2a)
}

pub fn field_border_hover() -> Rgba {
	rgb(0x4a_4a_4a)
}

/// The part of a number field up to its value.
pub fn field_fill() -> Rgba {
	rgb(0x29_29_29)
}

pub fn field_handle() -> Rgba {
	rgb(0x8b_8b_8b)
}

pub fn option_selected() -> Rgba {
	rgb(0x29_29_29)
}

pub fn option_selected_border() -> Rgba {
	rgb(0x60_60_60)
}

/// Blends with a bright color.
pub fn swatch_border() -> Rgba {
	rgba(0xff_ff_ff_40)
}

/// Has a contrast of 3:1 on the window.
pub fn switch_off_border() -> Rgba {
	rgb(0x60_60_60)
}

pub fn switch_off_block() -> Rgba {
	rgb(0x75_75_75)
}

/// The surface of a menu and a tooltip, over the other parts.
pub fn menu_background() -> Rgba {
	rgb(0x0e_0e_0e)
}

pub fn menu_border() -> Rgba {
	rgb(0x2f_2f_2f)
}

pub fn text() -> Rgba {
	rgb(0xff_ff_ff)
}

/// A label, an icon, and an option that is not selected.
pub fn text_muted() -> Rgba {
	rgb(0xa6_a6_a6)
}

/// A unit and a detail. Has a contrast of 4.5:1 on the fill of a field.
pub fn text_low() -> Rgba {
	rgb(0x90_90_90)
}

/// The picture of a profile that is not selected.
pub const fn silhouette_muted() -> Color {
	Color::new(0xa6, 0xa6, 0xa6)
}

pub fn accent() -> Rgba {
	rgb(0xff_4f_9a)
}

/// The fill of the field that the user changes, and selected text.
pub fn accent_surface() -> Rgba {
	rgb(0x5a_1f_3a)
}

pub fn text_on_accent_surface() -> Rgba {
	rgb(0xe3_b4_ca)
}

/// The colors of the viewport for each background behind the crosshair.
pub mod viewport {
	use deadeye::settings::PreviewBackground;
	use gpui::{Rgba, rgb, rgba};

	pub struct Colors {
		pub background: Rgba,
		/// The line between two pixels.
		pub grid: Rgba,
		/// The line at each number of the rulers.
		pub grid_major: Rgba,
		/// The measurement of the number that the user changes, and other text.
		pub mark: Rgba,
	}

	pub fn ruler_tick() -> Rgba {
		rgb(0x3d_3d_3d)
	}

	pub fn ruler_tick_major() -> Rgba {
		rgb(0x8b_8b_8b)
	}

	/// The part of the ruler that the crosshair covers.
	pub fn ruler_extent() -> Rgba {
		rgb(0x38_38_38)
	}

	pub fn colors(background: PreviewBackground) -> Colors {
		let on_light = |background| Colors {
			background: rgb(background),
			grid: rgba(0x00_00_00_12),
			grid_major: rgba(0x00_00_00_26),
			mark: rgb(0x00_00_00),
		};
		match background {
			PreviewBackground::Dark => Colors {
				background: rgb(0x1a_1a_1a),
				grid: rgb(0x20_20_20),
				grid_major: rgb(0x29_29_29),
				mark: super::accent(),
			},
			PreviewBackground::Light => on_light(0xe9_e9_e6),
			PreviewBackground::Sky => on_light(0x8c_b9_de),
			PreviewBackground::Sand => on_light(0xc9_a8_73),
			PreviewBackground::Grass => Colors {
				background: rgb(0x46_5e_35),
				grid: rgba(0xff_ff_ff_0c),
				grid_major: rgba(0xff_ff_ff_1c),
				mark: super::text(),
			},
		}
	}
}

#[cfg(windows)]
pub mod tray_menu {
	use gpui::{Pixels, Rems, px};

	use super::at_full_size;

	pub const WIDTH: Rems = at_full_size(252.0);
	pub const RADIUS: Rems = at_full_size(7.0);
	pub const BORDER_WIDTH: Pixels = px(1.0);
	/// The space above and below a group of rows.
	pub const PADDING: Rems = at_full_size(5.0);
	/// The label above a group of rows.
	pub const LABEL_HEIGHT: Rems = at_full_size(28.0);
	pub const ROW_HEIGHT: Rems = at_full_size(32.0);
	pub const PROFILE_ROW_HEIGHT: Rems = at_full_size(36.0);
	pub const ROW_PADDING: Rems = at_full_size(14.0);
}
