use gpui::{Div, ElementId, Rgba, Role, SharedString, Stateful, Toggled, div, prelude::*};

use super::{icon, text_tooltip};
use crate::settings_window::assets::Icon;
use crate::settings_window::keyboard::Control;
use crate::settings_window::theme;

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Control {
	let label = label.into();
	Control::new(id, Role::Button, label.clone(), |button| {
		button_face(button)
			.border_color(theme::field_border())
			.text_color(theme::text_muted())
			.hover(|button| {
				button
					.border_color(theme::field_border_hover())
					.text_color(theme::text())
			})
			.active(|button| button.bg(theme::row_pressed()))
			.child(label)
	})
}

/// The action that a form is for.
pub fn primary_button(
	id: impl Into<ElementId>,
	label: impl Into<SharedString>,
) -> Control {
	let label = label.into();
	Control::new(id, Role::Button, label.clone(), |button| {
		button_face(button)
			.bg(theme::option_selected())
			.border_color(theme::option_selected_border())
			.hover(|button| button.border_color(theme::text_muted()))
			.active(|button| button.bg(theme::row_pressed()))
			.child(label)
	})
}

fn button_face(button: Stateful<Div>) -> Stateful<Div> {
	button
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.h(theme::CONTROL_HEIGHT)
		.px_2p5()
		.border_1()
		.rounded(theme::RADIUS)
		.cursor_pointer()
}

/// The target is larger than the visible switch, which keeps its place at the edge.
pub fn switch(id: impl Into<ElementId>, label: &'static str, is_on: bool) -> Control {
	let (border, block) = if is_on {
		(theme::accent(), theme::accent())
	} else {
		(theme::switch_off_border(), theme::switch_off_block())
	};
	Control::new(id, Role::Switch, label, |switch| {
		switch
			.aria_toggled(toggled(is_on))
			.flex()
			.flex_none()
			.items_center()
			.h(theme::ICON_BUTTON_SIZE)
			.px_1()
			.mr_neg_1()
			.rounded(theme::RADIUS)
			.cursor_pointer()
			.child(
				div()
					.flex()
					.when(is_on, Styled::justify_end)
					.w(theme::SWITCH_WIDTH)
					.h(theme::SWITCH_HEIGHT)
					.p(theme::SWITCH_INSET)
					.border_1()
					.border_color(border)
					.rounded(theme::RADIUS_SMALL)
					.child(
						div()
							.w(theme::SWITCH_BLOCK_WIDTH)
							.h_full()
							.rounded_xs()
							.bg(block),
					),
			)
	})
}

fn toggled(is_on: bool) -> Toggled {
	if is_on { Toggled::True } else { Toggled::False }
}

pub fn icon_button(
	id: impl Into<ElementId>,
	icon: Icon,
	action: impl Into<SharedString>,
) -> Control {
	let action = action.into();
	icon_button_with_tooltip(id, icon, action.clone(), Some(action))
}

pub fn icon_button_with_tooltip(
	id: impl Into<ElementId>,
	icon: Icon,
	action: SharedString,
	tooltip: Option<impl Into<SharedString>>,
) -> Control {
	Control::new(id, Role::Button, action, |button| {
		icon_button_face(button, icon)
			.cursor_pointer()
			.hover(|button| button.bg(theme::row_pressed()))
			.when_some(tooltip, |button, text| button.tooltip(text_tooltip(text)))
	})
}

pub fn disabled_icon_button(
	id: impl Into<ElementId>,
	icon: Icon,
	action: &'static str,
	reason: &'static str,
) -> Stateful<Div> {
	icon_button_face(div().id(id), icon)
		.role(Role::Button)
		.aria_label(action)
		.aria_description(reason)
		.opacity(theme::INACTIVE_OPACITY)
		.tooltip(text_tooltip(reason))
}

fn icon_button_face(button: Stateful<Div>, icon_name: Icon) -> Stateful<Div> {
	button
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.size(theme::ICON_BUTTON_SIZE)
		.rounded(theme::RADIUS)
		.child(icon(icon_name, theme::ICON_SIZE, theme::text_muted()))
}

/// One of several options, or a part that is on or off.
pub fn option_button(
	id: impl Into<ElementId>,
	role: Role,
	label: &'static str,
	is_selected: bool,
	content: impl FnOnce(Rgba) -> Div,
) -> Control {
	let (background, border, border_hover, text) = if is_selected {
		(
			theme::option_selected(),
			theme::option_selected_border(),
			theme::text_low(),
			theme::text(),
		)
	} else {
		(
			theme::window_background(),
			theme::field_border(),
			theme::field_border_hover(),
			theme::text_low(),
		)
	};
	Control::new(id, role, label, |option| {
		option
			.aria_toggled(toggled(is_selected))
			.flex()
			.flex_1()
			.min_w_0()
			.items_center()
			.justify_center()
			.h(theme::CONTROL_HEIGHT)
			.border_1()
			.border_color(border)
			.rounded(theme::RADIUS)
			.bg(background)
			.text_color(text)
			.hover(|option| option.border_color(border_hover))
			.cursor_pointer()
			.child(content(text))
	})
}
