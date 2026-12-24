use gpui::{Div, Rgba, Role, SharedString, Stateful, div, prelude::*};

use crate::settings_window::{icons, theme};

pub fn icon(icon_font: &SharedString, glyph: &'static str, color: Rgba) -> Div {
	div()
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.font_family(icon_font.clone())
		.text_size(theme::ICON_SIZE)
		.text_color(color)
		.child(glyph)
}

pub fn muted_text(text: impl Into<SharedString>) -> Div {
	div().text_xs().text_color(theme::text_muted()).child(text.into())
}

pub fn toned_text(text: impl Into<SharedString>, tone: Tone) -> Div {
	let color = match tone {
		Tone::Neutral => theme::text_muted(),
		Tone::Good => theme::accent(),
		Tone::Warning => theme::warning(),
	};
	div().text_xs().text_color(color).child(text.into())
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
	#[default]
	Neutral,
	Good,
	Warning,
}

/// A short state that needs attention.
pub fn badge(text: impl Into<SharedString>) -> Div {
	div()
		.flex_none()
		.px_2()
		.py(theme::BADGE_PADDING_Y)
		.rounded(theme::RADIUS)
		.text_xs()
		.font_weight(gpui::FontWeight::MEDIUM)
		.text_color(theme::warning())
		.bg(theme::warning_tint())
		.child(text.into())
}

pub fn notice(
	id: &'static str,
	icon_font: &SharedString,
	text: impl Into<SharedString>,
) -> Stateful<Div> {
	let text = text.into();
	div()
		.id(id)
		.role(Role::Alert)
		.aria_label(text.clone())
		.flex()
		.items_center()
		.gap_2()
		.px_3()
		.py_2()
		.rounded(theme::RADIUS)
		.bg(theme::warning_tint())
		.child(icon(icon_font, icons::WARNING, theme::warning()))
		.child(div().flex_1().min_w_0().text_xs().text_color(theme::text()).child(text))
}
