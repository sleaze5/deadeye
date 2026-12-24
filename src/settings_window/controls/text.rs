use gpui::{Div, Rems, Rgba, Role, SharedString, Stateful, Svg, div, prelude::*, svg};

use crate::settings_window::assets::Icon;
use crate::settings_window::theme;

pub fn icon(icon: Icon, size: Rems, color: Rgba) -> Svg {
	svg().flex_none().path(icon.path()).size(size).text_color(color)
}

/// A square of a color, with an edge that keeps a dark color visible.
pub fn swatch(color: Rgba, size: Rems) -> Div {
	div()
		.flex_none()
		.size(size)
		.border_1()
		.border_color(theme::swatch_border())
		.rounded(theme::RADIUS_SMALL)
		.bg(color)
}

pub fn muted_text(text: impl Into<SharedString>) -> Div {
	div()
		.text_size(theme::TEXT_SMALL)
		.text_color(theme::text_muted())
		.child(text.into())
}

/// The result of an action, or a problem that the user should act on.
pub fn toned_text(text: impl Into<SharedString>, tone: Tone) -> Div {
	let line = div().flex().gap_2().text_size(theme::TEXT_SMALL);
	let line = match tone {
		Tone::Neutral => line.text_color(theme::text_muted()),
		Tone::Good => line,
		Tone::Warning => line.child(warning_icon()),
	};
	line.child(div().flex_1().min_w_0().child(text.into()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
	Neutral,
	Good,
	Warning,
}

pub fn heading(text: &'static str) -> Stateful<Div> {
	heading_of_level(text, 2).font_weight(theme::WEIGHT_STRONG)
}

/// The title of a group inside a section.
pub fn subheading(text: &'static str) -> Stateful<Div> {
	heading_of_level(text, 3)
}

fn heading_of_level(text: &'static str, level: usize) -> Stateful<Div> {
	div().id(text).role(Role::Heading).aria_label(text).aria_level(level).child(text)
}

/// A state that the user should know or act on.
pub fn notice(id: &'static str, text: impl Into<SharedString>) -> Stateful<Div> {
	let text = text.into();
	div()
		.id(id)
		.role(Role::Alert)
		.aria_label(text.clone())
		.flex()
		.flex_none()
		.items_center()
		.gap_2p5()
		.px(theme::PANE_PADDING)
		.py_2()
		.border_b_1()
		.border_color(theme::separator())
		.bg(theme::row_selected())
		.child(warning_icon())
		.child(div().flex_1().min_w_0().child(text))
}

fn warning_icon() -> Svg {
	icon(Icon::Warning, theme::ICON_SIZE, theme::accent())
}
