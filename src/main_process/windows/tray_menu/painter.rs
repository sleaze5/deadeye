use std::ptr;

use deadeye::canvas::{Area, Canvas};
use deadeye::crosshair::{Color, Crosshair};
use deadeye::render::render_silhouette;
use gpui::Rgba;
use windows_sys::Win32::Foundation::{COLORREF, HANDLE, RECT};
use windows_sys::Win32::Graphics::Gdi::{
	ANTIALIASED_QUALITY, AddFontMemResourceEx, CLIP_DEFAULT_PRECIS, CreateFontW,
	DEFAULT_CHARSET, DEFAULT_PITCH, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX,
	DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, FW_NORMAL, GdiFlush, HDC,
	HFONT, OUT_DEFAULT_PRECIS, RemoveFontMemResourceEx, SelectObject, SetBkMode,
	SetTextColor, TRANSPARENT,
};
use windows_sys::core::PCWSTR;
use windows_sys::w;

use super::{Item, Metrics, PlacedItem, TrayMenu};
use crate::settings_window::{REGULAR_FONT, theme};

const TEXT_LAYOUT: u32 =
	DT_LEFT | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS;

/// The font of the settings window, which GDI holds only while the menu is open.
pub struct MenuFont {
	resource: HANDLE,
	handle: HFONT,
}

impl MenuFont {
	pub fn load(metrics: Metrics) -> Self {
		let length = u32::try_from(REGULAR_FONT.len()).unwrap_or_default();
		let mut count = 0;
		// SAFETY: The font lives as long as the app, and GDI copies it.
		let resource = unsafe {
			AddFontMemResourceEx(
				REGULAR_FONT.as_ptr().cast(),
				length,
				ptr::null_mut(),
				&raw mut count,
			)
		};
		let handle = create_font(w!("Geist"), metrics.rems(theme::TEXT_BODY));
		Self { resource, handle }
	}
}

impl Drop for MenuFont {
	fn drop(&mut self) {
		// SAFETY: No context uses the font anymore, and it is freed once.
		unsafe {
			DeleteObject(self.handle);
			RemoveFontMemResourceEx(self.resource);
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
		let border = self.metrics.pixels(theme::tray_menu::BORDER_WIDTH);
		let layout = self.menu.layout();
		let mut canvas = Canvas::new(pixels, width);
		canvas.fill(whole, 0.0, to_color(theme::menu_border()));
		canvas.fill(
			whole.inset(border),
			radius - border,
			to_color(theme::menu_background()),
		);
		for separator in layout.separators {
			canvas.fill(separator, 0.0, to_color(theme::separator()));
		}
		for (index, placed) in layout.items.iter().enumerate() {
			self.paint_item(&mut canvas, placed, self.menu.highlighted == Some(index));
		}
		self.paint_scroll_position(&mut canvas, &layout.items);
		let padding = self.metrics.rems(theme::tray_menu::ROW_PADDING);
		let profile_label = Area {
			left: layout.profile_label.left + padding,
			width: layout.profile_label.width - 2.0 * padding,
			..layout.profile_label
		};
		self.write("Profile", profile_label, theme::text_low());
		for (index, placed) in layout.items.iter().enumerate() {
			self.write_label(placed, self.menu.highlighted == Some(index));
		}
		// SAFETY: The call has no preconditions.
		unsafe { GdiFlush() };
		Canvas::new(pixels, width).cut_out(whole, radius);
	}

	fn paint_item(
		&self,
		canvas: &mut Canvas<'_>,
		placed: &PlacedItem,
		is_highlighted: bool,
	) {
		let area = placed.area;
		let is_selected =
			matches!(placed.item, Item::Profile { is_selected: true, .. });
		let background = match (is_selected, is_highlighted) {
			(true, true) => theme::row_pressed(),
			(true, false) | (false, true) => theme::row_selected(),
			(false, false) => theme::menu_background(),
		};
		if is_highlighted && self.menu.is_keyboard_used {
			let ring_width = self.metrics.pixels(theme::FOCUS_RING_WIDTH);
			canvas.fill(area, 0.0, to_color(theme::text()));
			canvas.fill(area.inset(ring_width), 0.0, to_color(background));
		} else {
			canvas.fill(area, 0.0, to_color(background));
		}
		match &placed.item {
			Item::Profile { profile, is_selected } => {
				let color = if *is_selected || is_highlighted {
					Color::WHITE
				} else {
					theme::silhouette_muted()
				};
				self.paint_picture(canvas, area, &profile.crosshair, color);
				if *is_selected {
					let width = self.metrics.pixels(theme::SELECTION_BAR_WIDTH);
					let bar = Area { width, ..area };
					canvas.fill(bar, 0.0, to_color(theme::accent()));
				}
			},
			Item::Switch { is_on, .. } => {
				self.paint_switch(canvas, area, *is_on, background);
			},
			Item::Command { .. } => {},
		}
	}

	#[expect(
		clippy::cast_possible_truncation,
		clippy::cast_sign_loss,
		reason = "The row is inside the small menu."
	)]
	fn paint_picture(
		&self,
		canvas: &mut Canvas<'_>,
		row: Area,
		crosshair: &Crosshair,
		color: Color,
	) {
		let max_side_length = self.metrics.rems(theme::PROFILE_PICTURE_SIZE);
		let image = render_silhouette(
			crosshair,
			color,
			max_side_length as usize,
			self.metrics.rem_size / theme::BASE_TEXT_SIZE,
		);
		let width = self.metrics.rems(theme::PROFILE_PICTURE_WIDTH);
		let center_x = row.left + width / 2.0;
		let center_y = row.top + row.height / 2.0;
		canvas.draw_image(&image, center_x as usize, center_y as usize);
	}

	fn paint_switch(
		&self,
		canvas: &mut Canvas<'_>,
		row: Area,
		is_on: bool,
		background: Rgba,
	) {
		let metrics = self.metrics;
		let (width, height) =
			(metrics.rems(theme::SWITCH_WIDTH), metrics.rems(theme::SWITCH_HEIGHT));
		let frame = Area {
			left: row.left + row.width
				- metrics.rems(theme::tray_menu::ROW_PADDING)
				- width,
			top: row.top + ((row.height - height) / 2.0).round(),
			width,
			height,
		};
		let border = metrics.pixels(theme::tray_menu::BORDER_WIDTH);
		let radius = metrics.rems(theme::RADIUS_SMALL);
		let (frame_color, block_color) = if is_on {
			(theme::accent(), theme::accent())
		} else {
			(theme::switch_off_border(), theme::switch_off_block())
		};
		canvas.fill(frame, radius, to_color(frame_color));
		canvas.fill(frame.inset(border), radius - border, to_color(background));
		let inside = frame.inset(border + metrics.rems(theme::SWITCH_INSET));
		let block_width = metrics.rems(theme::SWITCH_BLOCK_WIDTH);
		let block = Area {
			left: if is_on {
				inside.left + inside.width - block_width
			} else {
				inside.left
			},
			width: block_width,
			..inside
		};
		canvas.fill(block, radius - border, to_color(block_color));
	}

	/// Shows which profiles of a long list are visible.
	fn paint_scroll_position(&self, canvas: &mut Canvas<'_>, items: &[PlacedItem]) {
		let menu = self.menu;
		let count = menu.content.profiles.len();
		let mut rows = items
			.iter()
			.filter(|placed| matches!(placed.item, Item::Profile { .. }))
			.map(|placed| placed.area);
		let (Some(first), visible_count) = (rows.next(), 1 + rows.count()) else {
			return;
		};
		if count <= visible_count {
			return;
		}
		let height = first.height * visible_count as f32;
		let share = |part: usize| height * part as f32 / count as f32;
		let width = self.metrics.pixels(theme::SCROLL_INDICATOR_WIDTH);
		let thumb = Area {
			left: first.left + first.width - width,
			top: first.top + share(menu.first_visible_profile),
			width,
			height: share(visible_count),
		};
		canvas.fill(thumb, 0.0, to_color(theme::field_border_hover()));
	}

	fn write_label(&self, placed: &PlacedItem, is_highlighted: bool) {
		let metrics = self.metrics;
		let padding = metrics.rems(theme::tray_menu::ROW_PADDING);
		let (label, start, end, color) = match &placed.item {
			Item::Switch { label, .. } => {
				let switch_width = metrics.rems(theme::SWITCH_WIDTH);
				(*label, padding, switch_width + 2.0 * padding, theme::text())
			},
			Item::Command { label, .. } => (*label, padding, padding, theme::text()),
			Item::Profile { profile, is_selected } => {
				let color = if *is_selected || is_highlighted {
					theme::text()
				} else {
					theme::text_muted()
				};
				let picture_width = metrics.rems(theme::PROFILE_PICTURE_WIDTH);
				(profile.name.as_str(), picture_width, padding, color)
			},
		};
		let area = Area {
			left: placed.area.left + start,
			width: placed.area.width - start - end,
			..placed.area
		};
		self.write(label, area, color);
	}

	#[expect(
		clippy::cast_possible_truncation,
		reason = "The label is inside the small menu."
	)]
	fn write(&self, text: &str, area: Area, color: Rgba) {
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
			let previous = SelectObject(self.context, self.menu.font.handle);
			SetTextColor(self.context, to_color_ref(color));
			DrawTextW(
				self.context,
				units.as_ptr(),
				length,
				&raw mut bounds,
				TEXT_LAYOUT,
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
