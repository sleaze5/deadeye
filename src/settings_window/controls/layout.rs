use gpui::{Div, div, prelude::*};

use crate::settings_window::theme;

/// A property with its label at the left.
pub fn row(label: impl IntoElement, control: impl IntoElement) -> Div {
	div()
		.flex()
		.items_center()
		.h(theme::CONTROL_HEIGHT)
		.child(div().flex_none().w(theme::LABEL_WIDTH).child(label))
		.child(control)
}

/// A label with its control at the right edge.
pub fn wide_row(label: impl IntoElement, control: impl IntoElement) -> Div {
	div()
		.flex()
		.items_center()
		.justify_between()
		.gap_2()
		.child(div().flex_1().min_w_0().truncate().child(label))
		.child(control)
}

pub fn options_row() -> Div {
	div().flex().flex_1().min_w_0().gap_1()
}
