use std::rc::Rc;

use gpui::{
	Context, Div, ElementId, Role, SharedString, Stateful, Toggled, div, prelude::*,
};

use super::{icon, text_tooltip};
use crate::settings_window::keyboard::Control;
use crate::settings_window::theme;

// Lets the track of a switch follow the pointer over its label.
const SWITCH_GROUP: &str = "switch";

pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Control {
	let label = label.into();
	Control::new(id, Role::Button, label.clone(), |button| {
		button_face(button, label)
			.cursor_pointer()
			.bg(theme::control())
			.hover(|button| button.bg(theme::hover()))
			.active(|button| button.bg(theme::selected()))
	})
}

pub fn disabled_button(
	id: impl Into<ElementId>,
	label: &'static str,
	reason: &'static str,
) -> Stateful<Div> {
	button_face(div().id(id), label)
		.role(Role::Button)
		.aria_label(label)
		.aria_description(reason)
		.opacity(theme::INACTIVE_OPACITY)
		.tooltip(text_tooltip(reason))
}

fn button_face<E: Styled + ParentElement>(
	button: E,
	label: impl Into<SharedString>,
) -> E {
	button
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.h(theme::CONTROL_HEIGHT)
		.px_3()
		.rounded(theme::RADIUS)
		.border_1()
		.border_color(theme::control_border())
		.text_xs()
		.font_weight(gpui::FontWeight::MEDIUM)
		.text_color(theme::text())
		.child(label.into())
}

pub fn switch(id: impl Into<ElementId>, label: &'static str, is_on: bool) -> Control {
	Control::new(id, Role::Switch, label, |switch| {
		switch
			.aria_toggled(toggled(is_on))
			.flex()
			.flex_none()
			.items_center()
			.gap_2()
			.h(theme::SEGMENT_HEIGHT)
			.cursor_pointer()
			.text_xs()
			.text_color(theme::text())
			.group(SWITCH_GROUP)
			.child(switch_state(is_on))
	})
}

fn toggled(is_on: bool) -> Toggled {
	if is_on { Toggled::True } else { Toggled::False }
}

fn switch_state(is_on: bool) -> Div {
	let (track_color, thumb_color, border_color) = if is_on {
		(theme::accent(), theme::window_background(), theme::accent())
	} else {
		(theme::control(), theme::text_muted(), theme::control_border())
	};
	div()
		.flex()
		.items_center()
		.gap_2()
		.child(div().text_color(theme::text_muted()).child(if is_on {
			"On"
		} else {
			"Off"
		}))
		.child(
			div()
				.w(theme::SWITCH_WIDTH)
				.h(theme::SWITCH_HEIGHT)
				.p(theme::SWITCH_PADDING)
				.rounded(theme::RADIUS)
				.bg(track_color)
				.border_1()
				.border_color(border_color)
				.when(!is_on, |track| {
					track.group_hover(SWITCH_GROUP, |track| track.bg(theme::hover()))
				})
				.flex()
				.when(is_on, Styled::justify_end)
				.child(
					div()
						.w(theme::SWITCH_THUMB_WIDTH)
						.h(theme::SWITCH_THUMB_HEIGHT)
						.rounded(theme::RADIUS)
						.bg(thumb_color),
				),
		)
}

/// A button that holds a state, such as one bar of the crosshair.
pub fn toggle_button(
	id: impl Into<ElementId>,
	label: &'static str,
	is_on: bool,
) -> Control {
	let (border, background, text) = if is_on {
		(theme::accent(), theme::accent_tint(), theme::accent())
	} else {
		(theme::control_border(), theme::control(), theme::text_muted())
	};
	Control::new(id, Role::Switch, label, |button| {
		button
			.aria_toggled(toggled(is_on))
			.flex()
			.flex_none()
			.items_center()
			.justify_center()
			.h(theme::SEGMENT_HEIGHT)
			.px_2()
			.rounded(theme::RADIUS)
			.border_1()
			.border_color(border)
			.bg(background)
			.text_xs()
			.font_weight(gpui::FontWeight::MEDIUM)
			.text_color(text)
			.child(label)
			.cursor_pointer()
			.hover(|button| button.bg(theme::hover()))
			.active(|button| button.bg(theme::selected()))
	})
}

pub fn icon_button(
	id: impl Into<ElementId>,
	icon_font: &SharedString,
	glyph: &'static str,
	action: impl Into<SharedString>,
) -> Control {
	let action = action.into();
	Control::new(id, Role::Button, action.clone(), |button| {
		button
			.flex()
			.flex_none()
			.items_center()
			.justify_center()
			.size(theme::CONTROL_HEIGHT)
			.rounded(theme::RADIUS)
			.cursor_pointer()
			.hover(|button| button.bg(theme::hover()))
			.active(|button| button.bg(theme::selected()))
			.tooltip(text_tooltip(action))
			.child(icon(icon_font, glyph, theme::text_muted()))
	})
}

pub fn segmented<V: 'static>(
	id: &str,
	label: &'static str,
	options: &[&'static str],
	selected: usize,
	on_select: impl Fn(&mut V, usize, &mut Context<V>) + 'static,
	cx: &Context<V>,
) -> Stateful<Div> {
	let on_select = Rc::new(on_select);
	div()
		.id(SharedString::from(id.to_owned()))
		.role(Role::RadioGroup)
		.aria_label(label)
		.flex()
		.flex_none()
		.rounded(theme::RADIUS)
		.bg(theme::inset())
		.border_1()
		.border_color(theme::control_border())
		.children(options.iter().enumerate().map(|(index, option)| {
			let on_select = Rc::clone(&on_select);
			let is_selected = selected == index;
			let id = SharedString::from(format!("{id}-{index}"));
			Control::new(id, Role::RadioButton, *option, |segment| {
				segment
					.aria_toggled(toggled(is_selected))
					.flex()
					.items_center()
					.h(theme::SEGMENT_HEIGHT)
					.px_3()
					.text_xs()
					.font_weight(gpui::FontWeight::MEDIUM)
					.cursor_pointer()
					.when(index > 0, |segment| {
						segment.border_l_1().border_color(theme::control_border())
					})
					.map(|segment| {
						if is_selected {
							segment.bg(theme::accent_fill()).text_color(theme::text())
						} else {
							segment.text_color(theme::text_muted()).hover(|segment| {
								segment.bg(theme::hover()).text_color(theme::text())
							})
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
