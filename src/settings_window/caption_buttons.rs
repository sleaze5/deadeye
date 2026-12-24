use gpui::{Div, Rgba, Role, Stateful, Window, WindowControlArea, div, prelude::*};

use super::assets::Icon;
use super::controls::icon;
use super::theme;

/// The buttons of the window and the area that drags it.
pub fn caption_bar(window: &Window) -> Div {
	let (maximize_icon, maximize_label) = if window.is_maximized() {
		(Icon::Restore, "Restore")
	} else {
		(Icon::Maximize, "Maximize")
	};
	div()
		.flex()
		.flex_none()
		.gap_1()
		.pt_2()
		.pr_2()
		.child(
			div()
				.id("drag-area")
				.flex_1()
				.h(theme::CAPTION_BUTTON_HEIGHT)
				.window_control_area(WindowControlArea::Drag),
		)
		.child(caption_button(
			"Minimize",
			Icon::Minimize,
			WindowControlArea::Min,
			theme::control(),
		))
		.child(caption_button(
			maximize_label,
			maximize_icon,
			WindowControlArea::Max,
			theme::control(),
		))
		.child(caption_button(
			"Close",
			Icon::Close,
			WindowControlArea::Close,
			theme::close_hover(),
		))
}

/// Windows handles the click and shows snap layouts through the control area.
fn caption_button(
	label: &'static str,
	icon_name: Icon,
	area: WindowControlArea,
	hover_background: Rgba,
) -> Stateful<Div> {
	div()
		.id(label)
		.role(Role::Button)
		.aria_label(label)
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.w(theme::CAPTION_BUTTON_WIDTH)
		.h(theme::CAPTION_BUTTON_HEIGHT)
		.rounded(theme::RADIUS_SMALL)
		.window_control_area(area)
		.hover(move |button| button.bg(hover_background))
		.child(icon(icon_name, theme::ICON_SIZE, theme::text_muted()))
}
