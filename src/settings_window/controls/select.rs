use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
	Anchor, Bounds, Context, Div, FocusHandle, KeyDownEvent, KeyUpEvent, MouseButton,
	MouseDownEvent, MouseMoveEvent, Pixels, Role, ScrollHandle, SharedString, Stateful,
	Window, anchored, deferred, div, prelude::*,
};

use super::buttons::icon_button_with_tooltip;
use super::{float_over_window, icon, pointer_layer};
use crate::settings_window::assets::Icon;
use crate::settings_window::keyboard::Control;
use crate::settings_window::theme;

const MENU_PRIORITY: usize = 2;

thread_local! {
	/// The width of each select trigger in the last frame, so that its menu opens at
	/// least as wide.
	static TRIGGER_WIDTHS: RefCell<HashMap<SharedString, Pixels>> =
		RefCell::new(HashMap::new());
}

fn remember_trigger_width(id: &SharedString, child_bounds: &[Bounds<Pixels>]) {
	if let Some(trigger) = child_bounds.first() {
		TRIGGER_WIDTHS.with_borrow_mut(|widths| {
			widths.insert(id.clone(), trigger.size.width);
		});
	}
}

struct MenuSize {
	pub min_width: Pixels,
	pub max_width: Pixels,
	pub max_height: Pixels,
}

fn menu_size(id: &SharedString, window: &Window) -> MenuSize {
	let trigger_width = TRIGGER_WIDTHS
		.with_borrow(|widths| widths.get(id).copied())
		.unwrap_or_default();
	let rem_size = window.rem_size();
	let min_width = trigger_width.max(theme::MENU_MIN_WIDTH.to_pixels(rem_size));
	let max_width = theme::MENU_MAX_WIDTH.to_pixels(rem_size).max(min_width);
	let window_margins = theme::MENU_MARGIN * 2.0;
	let window_size = window.viewport_size();
	MenuSize {
		min_width,
		max_width,
		max_height: theme::MENU_MAX_HEIGHT
			.to_pixels(rem_size)
			.min(window_size.height - window_margins),
	}
}

#[derive(Default)]
pub struct SelectOption {
	pub label: SharedString,
	/// A secondary fact, or the reason why nobody can choose the option.
	pub detail: SharedString,
	pub is_disabled: bool,
}

pub struct SelectSetup {
	pub id: SharedString,
	/// The name of the setting for screen readers.
	pub label: &'static str,
	pub selected_label: SharedString,
	pub selected_index: Option<usize>,
	pub options: Vec<SelectOption>,
	pub open_menu: Option<OpenMenu>,
}

#[derive(Clone)]
pub struct OpenMenu {
	pub highlighted_index: usize,
	pub focus: FocusHandle,
	pub scroll: ScrollHandle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectEvent {
	Open(usize),
	Close,
	Highlight(usize),
	Choose(usize),
}

/// A field that shows the selected option and opens the others.
pub fn select<V: 'static>(
	setup: SelectSetup,
	on_event: impl Fn(&mut V, SelectEvent, &mut Window, &mut Context<V>) + 'static,
	window: &Window,
	cx: &Context<V>,
) -> Div {
	let is_open = setup.open_menu.is_some();
	let trigger =
		Control::new(setup.id.clone(), Role::ComboBox, setup.label, |trigger| {
			trigger
				.aria_value(setup.selected_label.clone())
				.aria_expanded(is_open)
				.flex()
				.items_center()
				.gap_2()
				.w_full()
				.h(theme::LARGE_CONTROL_HEIGHT)
				.px_4()
				.rounded(theme::RADIUS)
				.bg(if is_open { theme::control() } else { theme::surface() })
				.cursor_pointer()
				.hover(|trigger| trigger.bg(theme::control()))
				.child(
					div()
						.flex_1()
						.min_w_0()
						.truncate()
						.child(setup.selected_label.clone()),
				)
				.child(icon(Icon::ChevronDown, theme::ICON_SIZE, theme::text_muted()))
		});
	menu_below(trigger, setup, on_event, window, cx)
}

/// A round button that opens a menu of actions.
pub fn menu_button<V: 'static>(
	setup: SelectSetup,
	on_event: impl Fn(&mut V, SelectEvent, &mut Window, &mut Context<V>) + 'static,
	window: &Window,
	cx: &Context<V>,
) -> Div {
	// A tooltip would cover the open menu.
	let tooltip = setup.open_menu.is_none().then_some(setup.label);
	let trigger = icon_button_with_tooltip(
		setup.id.clone(),
		Icon::More,
		setup.label.into(),
		tooltip,
	);
	menu_below(trigger, setup, on_event, window, cx).flex_none()
}

fn menu_below<V: 'static>(
	trigger: Control,
	setup: SelectSetup,
	on_event: impl Fn(&mut V, SelectEvent, &mut Window, &mut Context<V>) + 'static,
	window: &Window,
	cx: &Context<V>,
) -> Div {
	let on_event = Rc::new(on_event);
	let first_highlighted = setup.selected_index.unwrap_or(0);
	let trigger = trigger.on_click(cx.listener({
		let on_event = Rc::clone(&on_event);
		move |view, _, window, cx| {
			on_event(view, SelectEvent::Open(first_highlighted), window, cx);
		}
	}));
	let trigger_id = setup.id.clone();
	let container = div()
		.flex()
		.flex_col()
		.min_w_0()
		.child(trigger)
		.on_children_prepainted(move |bounds, _, _| {
			remember_trigger_width(&trigger_id, &bounds);
		})
		.on_key_down(cx.listener({
			let on_event = Rc::clone(&on_event);
			let is_open = setup.open_menu.is_some();
			move |view, event: &KeyDownEvent, window, cx| {
				if !is_open && matches!(event.keystroke.key.as_str(), "up" | "down") {
					cx.stop_propagation();
					on_event(view, SelectEvent::Open(first_highlighted), window, cx);
				}
			}
		}));
	let Some(open_menu) = setup.open_menu else {
		return container;
	};
	let dismiss_layer = pointer_layer(window).on_mouse_down(
		MouseButton::Left,
		cx.listener({
			let on_event = Rc::clone(&on_event);
			move |view, _: &MouseDownEvent, window, cx| {
				on_event(view, SelectEvent::Close, window, cx);
			}
		}),
	);
	let menu = MenuSetup {
		size: menu_size(&setup.id, window),
		id: setup.id,
		options: setup.options,
		selected_index: setup.selected_index,
		open_menu,
	};
	// An anchored element starts at its empty parent, below the trigger.
	container.child(float_over_window(dismiss_layer)).child(
		div().h_0().child(
			deferred(
				anchored()
					.snap_to_window_with_margin(theme::MENU_MARGIN)
					.anchor(Anchor::TopLeft)
					.child(select_menu(menu, &on_event, cx)),
			)
			.with_priority(MENU_PRIORITY),
		),
	)
}

struct MenuSetup {
	pub id: SharedString,
	pub size: MenuSize,
	pub options: Vec<SelectOption>,
	pub selected_index: Option<usize>,
	pub open_menu: OpenMenu,
}

fn select_menu<V: 'static, F>(
	setup: MenuSetup,
	on_event: &Rc<F>,
	cx: &Context<V>,
) -> Stateful<Div>
where
	F: Fn(&mut V, SelectEvent, &mut Window, &mut Context<V>) + 'static,
{
	let OpenMenu { highlighted_index, focus, scroll, .. } = setup.open_menu;
	let option_count = setup.options.len();
	let on_key_down = Rc::clone(on_event);
	let on_key_up = Rc::clone(on_event);
	let selected_index = setup.selected_index;
	let is_disabled =
		setup.options.get(highlighted_index).is_none_or(|option| option.is_disabled);
	div()
		.id(SharedString::from(format!("{}-menu", setup.id)))
		.role(Role::ListBox)
		.track_focus(&focus)
		.track_scroll(&scroll)
		.my_1()
		.min_w(setup.size.min_width)
		.max_w(setup.size.max_width)
		.max_h(setup.size.max_height)
		.overflow_y_scroll()
		.p_2()
		.rounded(theme::RADIUS)
		.bg(theme::surface())
		.shadow_lg()
		// Without occlusion, the pointer layer takes the press and closes the menu.
		.occlude()
		.on_key_down(cx.listener(move |view, event: &KeyDownEvent, window, cx| {
			let key = event.keystroke.key.as_str();
			let select_event =
				match highlighted_after(key, highlighted_index, option_count) {
					Some(index) => SelectEvent::Highlight(index),
					None if key == "escape" => SelectEvent::Close,
					None => return,
				};
			cx.stop_propagation();
			on_key_down(view, select_event, window, cx);
		}))
		// Controls click on key release, so the menu acts on release too.
		.on_key_up(cx.listener(move |view, event: &KeyUpEvent, window, cx| {
			if matches!(event.keystroke.key.as_str(), "enter" | "space") && !is_disabled
			{
				cx.stop_propagation();
				let event = choose_event(selected_index, highlighted_index);
				on_key_up(view, event, window, cx);
			}
		}))
		.children(setup.options.into_iter().enumerate().map(|(index, option)| {
			let on_hover = Rc::clone(on_event);
			let on_choose = Rc::clone(on_event);
			let is_selected = selected_index == Some(index);
			let is_disabled = option.is_disabled;
			option_row(index, option, highlighted_index == index)
				.aria_selected(is_selected)
				.on_mouse_move(cx.listener(
					move |view, _: &MouseMoveEvent, window, cx| {
						if highlighted_index != index {
							on_hover(view, SelectEvent::Highlight(index), window, cx);
						}
					},
				))
				.when(!is_disabled, |row| {
					row.on_click(cx.listener(move |view, _, window, cx| {
						on_choose(
							view,
							choose_event(selected_index, index),
							window,
							cx,
						);
					}))
				})
				.when(is_selected, |row| {
					row.child(icon(Icon::Check, theme::ICON_SIZE, theme::accent()))
				})
		}))
}

/// A click on the selected option only closes the menu.
fn choose_event(selected_index: Option<usize>, index: usize) -> SelectEvent {
	if selected_index == Some(index) {
		SelectEvent::Close
	} else {
		SelectEvent::Choose(index)
	}
}

fn option_row(
	index: usize,
	option: SelectOption,
	is_highlighted: bool,
) -> Stateful<Div> {
	let label = div().flex_1().min_w_0().truncate().child(option.label.clone());
	div()
		.id(index)
		.role(Role::ListBoxOption)
		.aria_label(option.label)
		.aria_description(option.detail.clone())
		.when(is_highlighted, StatefulInteractiveElement::aria_active_descendant)
		.flex()
		.items_center()
		.gap_3()
		.min_h(theme::MENU_ROW_HEIGHT)
		.px_3()
		.rounded(theme::RADIUS_SMALL)
		.when(is_highlighted, |row| row.bg(theme::control()))
		.child(if option.is_disabled {
			label.opacity(theme::INACTIVE_OPACITY)
		} else {
			label
		})
		.when(!option.is_disabled, Styled::cursor_pointer)
		.child(
			div()
				.flex_none()
				.text_size(theme::TEXT_SMALL)
				.text_color(theme::text_muted())
				.child(option.detail),
		)
}

fn highlighted_after(
	key: &str,
	highlighted_index: usize,
	option_count: usize,
) -> Option<usize> {
	let last = option_count.checked_sub(1)?;
	match key {
		"down" => Some((highlighted_index + 1).min(last)),
		"up" => Some(highlighted_index.saturating_sub(1)),
		"home" => Some(0),
		"end" => Some(last),
		_ => None,
	}
}
