use gpui::{Div, div, prelude::*};

use crate::settings_window::theme;

/// A setting with its label at the left.
pub fn row(label: &'static str, control: impl IntoElement) -> Div {
	div()
		.flex()
		.items_center()
		.gap_3()
		.child(
			div()
				.flex_none()
				.w(theme::LABEL_WIDTH)
				.text_color(theme::text_muted())
				.child(label),
		)
		.child(control)
}

/// A setting with its control at the right edge.
pub fn wide_row(label: impl IntoElement, control: impl IntoElement) -> Div {
	div()
		.flex()
		.items_center()
		.justify_between()
		.gap_3()
		.child(div().flex_1().min_w_0().child(label))
		.child(control)
}

pub fn card() -> Div {
	div()
		.flex()
		.flex_col()
		.flex_none()
		.gap_3()
		.p_4()
		.rounded(theme::RADIUS)
		.bg(theme::surface())
}
