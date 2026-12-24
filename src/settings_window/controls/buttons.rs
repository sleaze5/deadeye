use std::rc::Rc;

use gpui::{
	Context, Div, ElementId, Rgba, Role, SharedString, Stateful, Toggled, div,
	prelude::*,
};

use super::{icon, text_tooltip};
use crate::settings_window::assets::Icon;
use crate::settings_window::keyboard::Control;
use crate::settings_window::theme;

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Control {
	let label = label.into();
	Control::new(id, Role::Button, label.clone(), |button| {
		button_face(button)
			.bg(theme::control())
			.hover(|button| button.bg(theme::control_hover()))
			.active(|button| button.bg(theme::control_pressed()))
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
			.bg(theme::accent())
			.text_color(theme::text_on_accent())
			.hover(|button| button.bg(theme::accent_hover()))
			.active(|button| button.bg(theme::accent()))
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
		.px_4()
		.rounded(theme::RADIUS)
		.font_weight(theme::WEIGHT_STRONG)
		.cursor_pointer()
}

pub fn switch(id: impl Into<ElementId>, label: &'static str, is_on: bool) -> Control {
	let (track, track_hover) = if is_on {
		(theme::accent(), theme::accent_hover())
	} else {
		(theme::control_hover(), theme::control_pressed())
	};
	let padding = (theme::SWITCH_HEIGHT - theme::SWITCH_THUMB_SIZE) * 0.5;
	Control::new(id, Role::Switch, label, |switch| {
		switch
			.aria_toggled(toggled(is_on))
			.flex()
			.flex_none()
			.items_center()
			.when(is_on, Styled::justify_end)
			.w(theme::SWITCH_WIDTH)
			.h(theme::SWITCH_HEIGHT)
			.px(padding)
			.rounded(theme::SWITCH_HEIGHT * 0.5)
			.bg(track)
			.hover(|switch| switch.bg(track_hover))
			.cursor_pointer()
			.child(
				div()
					.size(theme::SWITCH_THUMB_SIZE)
					.rounded(theme::SWITCH_THUMB_SIZE * 0.5)
					.bg(theme::thumb()),
			)
	})
}

fn toggled(is_on: bool) -> Toggled {
	if is_on { Toggled::True } else { Toggled::False }
}

/// A round button with an icon, on the stage or next to a title.
pub fn icon_button(
	id: impl Into<ElementId>,
	icon: Icon,
	action: impl Into<SharedString>,
) -> Control {
	let action = action.into();
	icon_button_with_tooltip(id, icon, action.clone(), Some(action))
}

pub(super) fn icon_button_with_tooltip(
	id: impl Into<ElementId>,
	icon: Icon,
	action: SharedString,
	tooltip: Option<impl Into<SharedString>>,
) -> Control {
	Control::new(id, Role::Button, action, |button| {
		icon_button_face(button, icon)
			.cursor_pointer()
			.hover(|button| button.bg(theme::control_hover()))
			.active(|button| button.bg(theme::control_pressed()))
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
		.size(theme::CONTROL_HEIGHT)
		.rounded(theme::CONTROL_HEIGHT * 0.5)
		.bg(theme::control())
		.child(icon(icon_name, theme::ICON_SIZE, theme::text()))
}

/// One of several choices with a picture, or a part that is on or off.
pub fn choice(
	id: impl Into<ElementId>,
	role: Role,
	label: &'static str,
	is_selected: bool,
	content: impl FnOnce(Rgba) -> Div,
) -> Control {
	let (background, hover, picture) = if is_selected {
		(theme::accent_surface(), theme::accent_surface_hover(), theme::accent())
	} else {
		(theme::surface(), theme::control(), theme::text_muted())
	};
	Control::new(id, role, label, |choice| {
		choice
			.aria_toggled(toggled(is_selected))
			.flex()
			.flex_1()
			.min_w_0()
			.items_center()
			.justify_center()
			.h(theme::LARGE_CONTROL_HEIGHT)
			.rounded(theme::RADIUS)
			.bg(background)
			.hover(|choice| choice.bg(hover))
			.cursor_pointer()
			.child(content(picture))
	})
}

/// Exactly one of the options is selected.
pub fn segmented<V: 'static>(
	id: &'static str,
	label: &'static str,
	options: &[&'static str],
	selected: usize,
	on_select: impl Fn(&mut V, usize, &mut Context<V>) + 'static,
	cx: &Context<V>,
) -> Stateful<Div> {
	let on_select = Rc::new(on_select);
	div()
		.id(id)
		.role(Role::RadioGroup)
		.aria_label(label)
		.flex()
		.w_full()
		.p_1()
		.rounded(theme::RADIUS)
		.bg(theme::window_background())
		.children(options.iter().enumerate().map(|(index, option)| {
			let on_select = Rc::clone(&on_select);
			let is_selected = selected == index;
			let id = SharedString::from(format!("{id}-{index}"));
			Control::new(id, Role::RadioButton, *option, |segment| {
				segment
					.aria_toggled(toggled(is_selected))
					.flex()
					.flex_1()
					.items_center()
					.justify_center()
					.h(theme::CONTROL_HEIGHT)
					.rounded(theme::RADIUS * 0.75)
					.cursor_pointer()
					.map(|segment| {
						if is_selected {
							segment.bg(theme::accent_surface())
						} else {
							segment
								.text_color(theme::text_muted())
								.hover(|segment| segment.text_color(theme::text()))
						}
					})
					.child(*option)
			})
			.on_click(cx.listener(move |view, _, _, cx| {
				if !is_selected {
					on_select(view, index, cx);
				}
			}))
		}))
}
