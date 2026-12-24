use gpui::{
	AnyElement, App, Div, Rgba, Role, SharedString, Stateful, Window, div, prelude::*,
};

use super::icon;
use crate::settings_window::theme;

#[derive(IntoElement)]
pub struct Panel {
	header: AnyElement,
	content: Div,
	background: Rgba,
	has_content: bool,
}

impl Panel {
	fn new(header: impl IntoElement, background: Rgba) -> Self {
		Self {
			header: header.into_any_element(),
			content: div().flex().flex_col().gap_2().p(theme::PANEL_PADDING),
			background,
			has_content: false,
		}
	}
}

impl ParentElement for Panel {
	fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
		for element in elements {
			self.content.extend([element]);
			self.has_content = true;
		}
	}
}

impl RenderOnce for Panel {
	fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
		div()
			.flex()
			.flex_col()
			.flex_none()
			.w_full()
			.min_w_0()
			.rounded(theme::RADIUS)
			.bg(self.background)
			.border_1()
			.border_color(theme::border())
			.child(
				div()
					.flex()
					.flex_col()
					.flex_none()
					.w_full()
					.px(theme::PANEL_PADDING)
					.bg(theme::panel_header())
					.when(self.has_content, |strip| {
						strip.border_b_1().border_color(theme::border())
					})
					.child(self.header),
			)
			.when(self.has_content, |panel| panel.child(self.content))
	}
}

pub fn card(header: impl IntoElement) -> Panel {
	Panel::new(header, theme::surface())
}

pub fn profile_bar(header: impl IntoElement) -> Panel {
	Panel::new(header, theme::inset())
}

pub fn card_header(
	icon_font: &SharedString,
	glyph: &'static str,
	title: &'static str,
	trailing: Option<AnyElement>,
) -> Div {
	div()
		.flex()
		.items_center()
		.justify_between()
		.gap_3()
		.min_h(theme::PANEL_HEADER_HEIGHT)
		.child(card_title(icon_font, glyph, title))
		.children(trailing)
}

pub fn card_title(
	icon_font: &SharedString,
	glyph: &'static str,
	title: &'static str,
) -> Stateful<Div> {
	div()
		.id(title)
		.role(Role::Heading)
		.aria_label(title)
		.aria_level(2)
		.flex()
		.flex_none()
		.items_center()
		.gap_2()
		.child(icon(icon_font, glyph, theme::text_muted()))
		.child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).child(title))
}

/// A setting with its label at the left.
pub fn row(label: &'static str, control: impl IntoElement) -> Div {
	div()
		.flex()
		.w_full()
		.min_w_0()
		.items_center()
		.gap_2()
		.min_h(theme::CONTROL_HEIGHT)
		.child(div().w(theme::LABEL_WIDTH).flex_none().text_xs().child(label))
		.child(control)
}
