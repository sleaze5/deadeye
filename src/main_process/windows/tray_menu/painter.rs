use std::ptr;

use deadeye::canvas::{Area, Canvas};
use deadeye::crosshair::Color;
use deadeye::render::render_thumbnail;
use gpui::Rgba;
use windows_sys::Win32::Foundation::{COLORREF, HANDLE, RECT};
use windows_sys::Win32::Graphics::Gdi::{
	ANTIALIASED_QUALITY, AddFontMemResourceEx, CLIP_DEFAULT_PRECIS, CreateFontW,
	DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX,
	DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, FW_NORMAL, GdiFlush, HDC,
	HFONT, OUT_DEFAULT_PRECIS, RemoveFontMemResourceEx, SelectObject, SetBkMode,
	SetTextColor, TRANSPARENT,
};
use windows_sys::core::PCWSTR;
use windows_sys::w;

use super::{Item, Metrics, PlacedItem, TrayMenu};
use crate::settings_window::{MEDIUM_FONT, SEMIBOLD_FONT, theme};

const BORDER_WIDTH: f32 = 1.0;
const FOCUS_RING_WIDTH: f32 = 2.0;
const SELECTION_RING_WIDTH: f32 = 3.0;
const SCROLL_INDICATOR_WIDTH: f32 = 4.0;
const TEXT_LAYOUT: u32 = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS;

/// The fonts of the settings window, which GDI holds only while the menu is open.
pub struct Fonts {
	resources: [HANDLE; 2],
	row: HFONT,
	tile: HFONT,
	selected_tile: HFONT,
}

impl Fonts {
	pub fn load(metrics: Metrics) -> Self {
		let resources = [MEDIUM_FONT, SEMIBOLD_FONT].map(|font| {
			let length = u32::try_from(font.len()).unwrap_or_default();
			let mut count = 0;
			// SAFETY: The font lives as long as the app, and GDI copies it.
			unsafe {
				AddFontMemResourceEx(
					font.as_ptr().cast(),
					length,
					ptr::null_mut(),
					&raw mut count,
				)
			}
		});
		let medium = w!("Onest Medium");
		let semibold = w!("Onest SemiBold");
		let small = metrics.rems(theme::TEXT_SMALL);
		Self {
			resources,
			row: create_font(semibold, metrics.rems(theme::TEXT_BODY)),
			tile: create_font(medium, small),
			selected_tile: create_font(semibold, small),
		}
	}
}

impl Drop for Fonts {
	fn drop(&mut self) {
		// SAFETY: No context uses the fonts anymore, and each is freed once.
		unsafe {
			for font in [self.row, self.tile, self.selected_tile] {
				DeleteObject(font);
			}
			for resource in self.resources {
				RemoveFontMemResourceEx(resource);
			}
		}
	}
}

pub struct Painter<'a> {
	context: HDC,
	menu: &'a TrayMenu,
	metrics: Metrics,
}

impl<'a> Painter<'a> {
	/// The painter must not outlive the context.
	pub fn new(context: HDC, menu: &'a TrayMenu) -> Self {
		// SAFETY: The context is valid during the call.
		unsafe { SetBkMode(context, TRANSPARENT.cast_signed()) };
		Self { context, menu, metrics: menu.metrics }
	}

	pub fn paint(&self, pixels: &mut [u32]) {
		let size = self.menu.size;
		let width = usize::try_from(size.cx).unwrap_or_default();
		let whole =
			Area { left: 0.0, top: 0.0, width: size.cx as f32, height: size.cy as f32 };
		let radius = self.metrics.rems(theme::tray_menu::RADIUS);
		let border = self.metrics.pixels(BORDER_WIDTH);
		let items = self.menu.items();
		let mut canvas = Canvas::new(pixels, width);
		canvas.fill(whole, 0.0, to_color(theme::control()));
		canvas.fill(
			whole.inset(border),
			radius - border,
			to_color(theme::window_background()),
		);
		for (index, placed) in items.iter().enumerate() {
			self.paint_shape(&mut canvas, placed, self.menu.highlighted == Some(index));
		}
		self.paint_scroll_position(&mut canvas, &items);
		for placed in &items {
			self.write_label(placed);
		}
		// SAFETY: The call has no preconditions.
		unsafe { GdiFlush() };
		Canvas::new(pixels, width).cut_out(whole, radius);
	}

	fn paint_shape(
		&self,
		canvas: &mut Canvas<'_>,
		placed: &PlacedItem,
		is_highlighted: bool,
	) {
		let area = placed.area;
		let is_focused = is_highlighted && self.menu.is_keyboard_used;
		match &placed.item {
			Item::Tile { profile, is_selected } => {
				let radius = self.metrics.rems(theme::tray_menu::TILE_RADIUS);
				let fill = match (is_selected, is_highlighted) {
					(true, true) => theme::accent_surface_hover(),
					(true, false) => theme::accent_surface(),
					(false, true) => theme::control(),
					(false, false) => theme::surface(),
				};
				let ring = if is_focused {
					Some((theme::text(), FOCUS_RING_WIDTH))
				} else {
					is_selected.then(|| (theme::accent(), SELECTION_RING_WIDTH))
				};
				self.fill_ringed(canvas, area, radius, fill, ring);
				self.paint_picture(canvas, area, profile);
			},
			Item::Switch { is_on, .. } => {
				self.paint_row(canvas, area, is_highlighted, is_focused);
				self.paint_switch(canvas, area, *is_on);
			},
			Item::Command { .. } => {
				self.paint_row(canvas, area, is_highlighted, is_focused);
			},
		}
	}

	fn paint_row(
		&self,
		canvas: &mut Canvas<'_>,
		area: Area,
		is_highlighted: bool,
		is_focused: bool,
	) {
		if is_highlighted {
			let radius = self.metrics.rems(theme::tray_menu::ROW_RADIUS);
			let ring = is_focused.then(|| (theme::text(), FOCUS_RING_WIDTH));
			self.fill_ringed(canvas, area, radius, theme::surface(), ring);
		}
	}

	fn fill_ringed(
		&self,
		canvas: &mut Canvas<'_>,
		area: Area,
		radius: f32,
		fill: Rgba,
		ring: Option<(Rgba, f32)>,
	) {
		let Some((color, width)) = ring else {
			canvas.fill(area, radius, to_color(fill));
			return;
		};
		let width = self.metrics.pixels(width);
		canvas.fill(area, radius, to_color(color));
		canvas.fill(area.inset(width), radius - width, to_color(fill));
	}

	#[expect(
		clippy::cast_possible_truncation,
		clippy::cast_sign_loss,
		reason = "The tile is inside the small menu."
	)]
	fn paint_picture(
		&self,
		canvas: &mut Canvas<'_>,
		tile: Area,
		profile: &deadeye::profiles::Profile,
	) {
		let max_side_length = self.metrics.rems(theme::tray_menu::PICTURE_SIZE);
		let image = render_thumbnail(
			&profile.crosshair,
			max_side_length as usize,
			self.metrics.monitor_scale,
		);
		let label_height = self.metrics.rems(theme::tray_menu::TILE_LABEL_HEIGHT);
		let center_x = tile.left + tile.width / 2.0;
		let center_y = tile.top + (tile.height - label_height * 0.8) / 2.0;
		canvas.draw_image(&image, center_x as usize, center_y as usize);
	}

	fn paint_switch(&self, canvas: &mut Canvas<'_>, row: Area, is_on: bool) {
		let metrics = self.metrics;
		let (width, height) =
			(metrics.rems(theme::SWITCH_WIDTH), metrics.rems(theme::SWITCH_HEIGHT));
		let thumb_size = metrics.rems(theme::SWITCH_THUMB_SIZE);
		let inset = (height - thumb_size) / 2.0;
		let track = Area {
			left: row.left + row.width
				- metrics.rems(theme::tray_menu::ROW_PADDING)
				- width,
			top: row.top + ((row.height - height) / 2.0).round(),
			width,
			height,
		};
		let color = if is_on { theme::accent() } else { theme::control_hover() };
		canvas.fill(track, height / 2.0, to_color(color));
		let offset = if is_on { width - inset - thumb_size } else { inset };
		let thumb = Area {
			left: track.left + offset,
			top: track.top + inset,
			width: thumb_size,
			height: thumb_size,
		};
		canvas.fill(thumb, thumb_size / 2.0, to_color(theme::thumb()));
	}

	/// Shows which profiles of a long list are visible.
	fn paint_scroll_position(&self, canvas: &mut Canvas<'_>, items: &[PlacedItem]) {
		let menu = self.menu;
		let (row_count, visible_count) =
			(menu.tile_row_count(), menu.visible_tile_rows());
		if row_count <= visible_count {
			return;
		}
		let Some(first) =
			items.iter().find(|placed| matches!(placed.item, Item::Tile { .. }))
		else {
			return;
		};
		let gap = self.metrics.rems(theme::tray_menu::TILE_GAP);
		let height = self.metrics.tiles_height(visible_count) - 2.0 * gap;
		let share = |count: usize| height * count as f32 / row_count as f32;
		let width = self.metrics.pixels(SCROLL_INDICATOR_WIDTH);
		let padding = self.metrics.rems(theme::tray_menu::PADDING);
		let thumb = Area {
			left: menu.size.cx as f32 - f32::midpoint(padding, width),
			top: first.area.top + share(menu.first_tile_row),
			width,
			height: share(visible_count),
		};
		canvas.fill(thumb, width / 2.0, to_color(theme::control_hover()));
	}

	fn write_label(&self, placed: &PlacedItem) {
		let area = placed.area;
		let fonts = &self.menu.fonts;
		let padding = self.metrics.rems(theme::tray_menu::ROW_PADDING);
		let row = Area {
			left: area.left + padding,
			width: area.width - 2.0 * padding,
			..area
		};
		match &placed.item {
			Item::Switch { label, .. } => {
				let switch_width = self.metrics.rems(theme::SWITCH_WIDTH) + padding;
				let row = Area { width: row.width - switch_width, ..row };
				self.write(fonts.row, label, row, theme::text(), DT_LEFT);
			},
			Item::Command { label, .. } => {
				self.write(fonts.row, label, row, theme::text(), DT_LEFT);
			},
			Item::Tile { profile, is_selected } => {
				let height = self.metrics.rems(theme::tray_menu::TILE_LABEL_HEIGHT);
				let label =
					Area { top: area.top + area.height - height, height, ..area }
						.inset(self.metrics.pixels(SELECTION_RING_WIDTH));
				let (font, color) = if *is_selected {
					(fonts.selected_tile, theme::text())
				} else {
					(fonts.tile, theme::text_muted())
				};
				self.write(font, &profile.name, label, color, DT_CENTER);
			},
		}
	}

	#[expect(
		clippy::cast_possible_truncation,
		reason = "The label is inside the small menu."
	)]
	fn write(&self, font: HFONT, text: &str, area: Area, color: Rgba, alignment: u32) {
		let units: Vec<u16> = text.encode_utf16().collect();
		let length = i32::try_from(units.len()).unwrap_or(i32::MAX);
		let mut bounds = RECT {
			left: area.left as i32,
			top: area.top as i32,
			right: (area.left + area.width) as i32,
			bottom: (area.top + area.height) as i32,
		};
		// SAFETY: The context and the font are valid, and the text has `length` units.
		unsafe {
			let previous = SelectObject(self.context, font);
			SetTextColor(self.context, to_color_ref(color));
			DrawTextW(
				self.context,
				units.as_ptr(),
				length,
				&raw mut bounds,
				TEXT_LAYOUT | alignment,
			);
			SelectObject(self.context, previous);
		}
	}
}

#[expect(clippy::cast_possible_truncation, reason = "The text of a menu is small.")]
fn create_font(name: PCWSTR, size: f32) -> HFONT {
	// SAFETY: The name is a valid string. Windows replaces an unknown font.
	unsafe {
		CreateFontW(
			// A negative height is the size of the characters without their leading.
			-(size as i32),
			0,
			0,
			0,
			FW_NORMAL.cast_signed(),
			0,
			0,
			0,
			u32::from(DEFAULT_CHARSET),
			u32::from(OUT_DEFAULT_PRECIS),
			u32::from(CLIP_DEFAULT_PRECIS),
			u32::from(ANTIALIASED_QUALITY),
			u32::from(DEFAULT_PITCH),
			name,
		)
	}
}

#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss,
	reason = "A channel is from 0 to 1."
)]
fn to_color(color: Rgba) -> Color {
	let [red, green, blue] =
		[color.r, color.g, color.b].map(|channel| (channel * 255.0).round() as u8);
	Color::new(red, green, blue)
}

/// GDI takes red from the lowest byte.
fn to_color_ref(color: Rgba) -> COLORREF {
	let Color { red, green, blue, .. } = to_color(color);
	u32::from_le_bytes([red, green, blue, 0])
}
