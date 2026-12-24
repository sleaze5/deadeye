use gpui::{Div, Rems, Rgba, Role, SharedString, Stateful, Svg, div, prelude::*, svg};

use crate::settings_window::assets::Icon;
use crate::settings_window::theme;

pub fn icon(icon: Icon, size: Rems, color: Rgba) -> Svg {
	svg().flex_none().path(icon.path()).size(size).text_color(color)
}

pub fn muted_text(text: impl Into<SharedString>) -> Div {
	div()
		.text_size(theme::TEXT_SMALL)
		.text_color(theme::text_muted())
		.child(text.into())
}

pub fn toned_text(text: impl Into<SharedString>, tone: Tone) -> Div {
	let color = match tone {
		Tone::Neutral => theme::text_muted(),
		Tone::Good => theme::text(),
		Tone::Warning => theme::warning(),
	};
	div().text_size(theme::TEXT_SMALL).text_color(color).child(text.into())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
	Neutral,
	Good,
	Warning,
}

/// The name of the profile or of a page.
pub fn title(text: impl Into<SharedString>) -> Stateful<Div> {
	heading_text("title", text.into(), 1)
		.flex_1()
		.min_w_0()
		.truncate()
		.text_size(theme::TEXT_TITLE)
		.font_weight(theme::WEIGHT_TITLE)
}

pub fn heading(text: &'static str) -> Stateful<Div> {
	heading_text(text, text.into(), 2)
		.text_size(theme::TEXT_HEADING)
		.font_weight(theme::WEIGHT_STRONG)
}

fn heading_text(id: &'static str, text: SharedString, level: usize) -> Stateful<Div> {
	div()
		.id(id)
		.role(Role::Heading)
		.aria_label(text.clone())
		.aria_level(level)
		.child(text)
}

/// A state that the user should know or act on.
pub fn notice(id: &'static str, text: impl Into<SharedString>) -> Stateful<Div> {
	let text = text.into();
	div()
		.id(id)
		.role(Role::Alert)
		.aria_label(text.clone())
		.flex()
		.items_center()
		.gap_3()
		.p_4()
		.rounded(theme::RADIUS)
		.bg(theme::warning_surface())
		.text_size(theme::TEXT_SMALL)
		.child(icon(Icon::Warning, theme::ICON_SIZE, theme::warning()))
		.child(div().flex_1().min_w_0().child(text))
}
