use gpui::Rgba;
use windows_sys::Win32::Foundation::{COLORREF, RECT};
use windows_sys::Win32::Graphics::Gdi::{
	CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateFontW, CreateSolidBrush,
	DEFAULT_CHARSET, DEFAULT_PITCH, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_RIGHT,
	DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, FW_NORMAL, FillRect, GdiFlush,
	HDC, HFONT, OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows_sys::core::PCWSTR;
use windows_sys::w;

use super::{MAX_VISIBLE_PROFILES, Metrics, PlacedRow, Row, TrayMenu};
use crate::settings_window::{icons, theme};

/// Every supported Windows version has both fonts.
const TEXT_FONT: PCWSTR = w!("Segoe UI");
const ICON_FONT: PCWSTR = w!("Segoe MDL2 Assets");
const OPAQUE: u32 = 0xFF00_0000;
const TEXT_LAYOUT: u32 = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS;

pub struct Painter {
	context: HDC,
	metrics: Metrics,
	text_font: HFONT,
	icon_font: HFONT,
}

impl Painter {
	/// The painter must not outlive the context.
	pub fn new(context: HDC, metrics: Metrics) -> Self {
		// SAFETY: The context is valid during the call.
		unsafe { SetBkMode(context, TRANSPARENT.cast_signed()) };
		Self {
			context,
			metrics,
			text_font: create_font(
				TEXT_FONT,
				metrics.rems(theme::tray_menu::TEXT_SIZE),
			),
			icon_font: create_font(ICON_FONT, metrics.rems(theme::ICON_SIZE)),
		}
	}

	pub fn paint(&self, menu: &TrayMenu, pixels: &mut [u32]) {
		let whole = RECT { left: 0, top: 0, right: menu.size.cx, bottom: menu.size.cy };
		self.fill_framed(whole, theme::overlay(), theme::border_strong());
		let rows = menu.rows();
		for (index, placed) in rows.iter().enumerate() {
			let is_highlighted = menu.highlighted == Some(index);
			self.paint_row(placed, is_highlighted, menu.is_keyboard_used);
		}
		self.paint_scroll_position(menu, &rows);
		// GDI clears the alpha of the pixels that it draws.
		// SAFETY: The call has no preconditions.
		unsafe { GdiFlush() };
		for pixel in pixels {
			*pixel |= OPAQUE;
		}
	}

	fn paint_row(&self, placed: &PlacedRow, is_highlighted: bool, is_focused: bool) {
		let bounds = placed.bounds;
		if is_highlighted && is_focused {
			self.fill_framed(bounds, theme::hover(), theme::focus_border());
		} else if is_highlighted {
			self.fill(bounds, theme::hover());
		}
		let inset = self.metrics.rems(theme::tray_menu::ROW_PADDING);
		let inner =
			RECT { left: bounds.left + inset, right: bounds.right - inset, ..bounds };
		match &placed.row {
			Row::Separator => {
				let line = self.metrics.pixels(theme::tray_menu::LINE_WIDTH);
				let top = bounds.top + self.metrics.pixels(theme::tray_menu::PADDING);
				let line = RECT { top, bottom: top + line, ..bounds };
				self.fill(line, theme::border_strong());
			},
			Row::Heading(label) => self.draw_text(label, inner, theme::text_muted()),
			Row::Command { label, .. } => self.draw_text(label, inner, theme::text()),
			Row::Switch { label, is_on, .. } => {
				self.draw_text(label, inner, theme::text());
				self.paint_switch(inner, *is_on);
			},
			Row::Profile { name, is_selected } => {
				let icon_width = self.metrics.rems(theme::ICON_SIZE) + inset;
				let text = RECT { right: inner.right - icon_width, ..inner };
				self.draw_text(name, text, theme::text());
				if *is_selected {
					let layout = DT_RIGHT | DT_SINGLELINE | DT_VCENTER;
					self.draw(
						self.icon_font,
						icons::CHECK,
						inner,
						theme::accent(),
						layout,
					);
				}
			},
		}
	}

	fn paint_switch(&self, row: RECT, is_on: bool) {
		let pixels = |length| self.metrics.pixels(length);
		let (width, height) =
			(pixels(theme::SWITCH_WIDTH), pixels(theme::SWITCH_HEIGHT));
		let top = i32::midpoint(row.top, row.bottom) - height / 2;
		let track = RECT {
			left: row.right - width,
			top,
			right: row.right,
			bottom: top + height,
		};
		let (fill, border, thumb_color) = if is_on {
			(theme::accent(), theme::accent(), theme::window_background())
		} else {
			(theme::control(), theme::control_border(), theme::text_muted())
		};
		self.fill_framed(track, fill, border);
		let inset =
			pixels(theme::SWITCH_PADDING) + pixels(theme::tray_menu::LINE_WIDTH);
		let thumb_width = pixels(theme::SWITCH_THUMB_WIDTH);
		let left =
			if is_on { track.right - inset - thumb_width } else { track.left + inset };
		let thumb = RECT {
			left,
			top: track.top + inset,
			right: left + thumb_width,
			bottom: track.bottom - inset,
		};
		self.fill(thumb, thumb_color);
		let gap = self.metrics.rems(theme::tray_menu::ROW_PADDING);
		let state = RECT { right: track.left - gap, ..row };
		let layout = DT_RIGHT | TEXT_LAYOUT;
		let text = if is_on { "On" } else { "Off" };
		self.draw(self.text_font, text, state, theme::text_muted(), layout);
	}

	/// Shows which part of a long profile list is visible.
	fn paint_scroll_position(&self, menu: &TrayMenu, rows: &[PlacedRow]) {
		let count = i32::try_from(menu.content.profile_names.len()).unwrap_or(i32::MAX);
		let visible_count = i32::try_from(MAX_VISIBLE_PROFILES).unwrap_or(i32::MAX);
		let first = i32::try_from(menu.first_profile).unwrap_or_default();
		let mut profiles =
			rows.iter().filter(|placed| matches!(placed.row, Row::Profile { .. }));
		let (Some(top), Some(bottom)) = (profiles.next(), profiles.next_back()) else {
			return;
		};
		if count <= visible_count {
			return;
		}
		let (top, bottom, right) =
			(top.bounds.top, bottom.bounds.bottom, top.bounds.right);
		let position_of = |index: i32| top + (bottom - top) * index / count;
		let thumb = RECT {
			left: right - self.metrics.pixels(theme::SCROLL_INDICATOR_WIDTH) / 2,
			top: position_of(first),
			right,
			bottom: position_of(first + visible_count),
		};
		self.fill(thumb, theme::control_border());
	}

	fn draw_text(&self, text: &str, bounds: RECT, color: Rgba) {
		self.draw(self.text_font, text, bounds, color, DT_LEFT | TEXT_LAYOUT);
	}

	fn draw(
		&self,
		font: HFONT,
		text: &str,
		mut bounds: RECT,
		color: Rgba,
		layout: u32,
	) {
		let units: Vec<u16> = text.encode_utf16().collect();
		let length = i32::try_from(units.len()).unwrap_or(i32::MAX);
		// SAFETY: The context and the font are valid, and the text has `length` units.
		unsafe {
			let previous = SelectObject(self.context, font);
			SetTextColor(self.context, to_color_ref(color));
			DrawTextW(self.context, units.as_ptr(), length, &raw mut bounds, layout);
			SelectObject(self.context, previous);
		}
	}

	fn fill_framed(&self, bounds: RECT, fill: Rgba, border: Rgba) {
		let line = self.metrics.pixels(theme::tray_menu::LINE_WIDTH);
		self.fill(bounds, border);
		let inner = RECT {
			left: bounds.left + line,
			top: bounds.top + line,
			right: bounds.right - line,
			bottom: bounds.bottom - line,
		};
		self.fill(inner, fill);
	}

	fn fill(&self, bounds: RECT, color: Rgba) {
		// SAFETY: The context is valid, and the brush is freed once after its use.
		unsafe {
			let brush = CreateSolidBrush(to_color_ref(color));
			FillRect(self.context, &raw const bounds, brush);
			DeleteObject(brush);
		}
	}
}

impl Drop for Painter {
	fn drop(&mut self) {
		// SAFETY: No context uses the fonts anymore, and each is freed once.
		unsafe {
			DeleteObject(self.text_font);
			DeleteObject(self.icon_font);
		}
	}
}

fn create_font(name: PCWSTR, height: i32) -> HFONT {
	// SAFETY: The name is a valid string. Windows replaces an unknown font.
	unsafe {
		CreateFontW(
			// A negative height is the size of the characters without their leading.
			-height,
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
			u32::from(CLEARTYPE_QUALITY),
			u32::from(DEFAULT_PITCH),
			name,
		)
	}
}

/// GDI takes red from the lowest byte.
#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss,
	reason = "A channel is from 0 to 1."
)]
fn to_color_ref(color: Rgba) -> COLORREF {
	let [red, green, blue] =
		[color.r, color.g, color.b].map(|channel| (channel * 255.0).round() as u32);
	red | green << 8 | blue << 16
}
