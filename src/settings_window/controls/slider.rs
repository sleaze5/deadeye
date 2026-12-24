use std::cell::Cell;
use std::rc::Rc;

use gpui::{
	AccessibleAction, AnyElement, Bounds, Context, Div, ElementId, Entity,
	KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
	MouseUpEvent, Pixels, Point, Role, SharedString, Stateful, Window, canvas, div,
	point, prelude::*, px, relative,
};

use super::{float_over_window, pointer_layer};
use crate::settings_window::keyboard::Control;
use crate::settings_window::theme;

const PAGE_SHARE: i32 = 10;

pub struct SliderSetup {
	pub id: ElementId,
	pub label: SharedString,
	pub value: i32,
	pub minimum: i32,
	pub maximum: i32,
	pub track_bounds: Rc<Cell<Bounds<Pixels>>>,
	pub is_dragging: bool,
}

impl SliderSetup {
	fn fraction(&self) -> f32 {
		(self.value - self.minimum) as f32 / (self.maximum - self.minimum) as f32
	}
}

/// The `bool` of `on_change` is true when the drag or the key press ends.
pub fn slider<V: 'static>(
	setup: SliderSetup,
	on_drag_start: impl Fn(&mut V, &mut Context<V>) + 'static,
	on_change: impl Fn(&mut V, i32, bool, &mut Context<V>) + 'static,
	window: &Window,
	cx: &Context<V>,
) -> Div {
	let on_change = Rc::new(on_change);
	let fraction = setup.fraction();
	let SliderSetup { value, minimum, maximum, .. } = setup;
	let value_after = move |key: &str| {
		let page = ((maximum - minimum) / PAGE_SHARE).max(1);
		let changed = match key {
			"left" | "down" => value - 1,
			"right" | "up" => value + 1,
			"pagedown" => value - page,
			"pageup" => value + page,
			"home" => minimum,
			"end" => maximum,
			_ => return None,
		};
		Some(changed.clamp(minimum, maximum))
	};
	let entity = cx.entity();
	let step = |action: AccessibleAction, change: i32| {
		let on_change = Rc::clone(&on_change);
		let entity: Entity<V> = entity.clone();
		move |track: Stateful<Div>| {
			track.on_a11y_action(action, move |_, _, cx| {
				entity.update(cx, |view, cx| {
					let changed = (value + change).clamp(minimum, maximum);
					on_change(view, changed, true, cx);
				});
			})
		}
	};
	let increment = step(AccessibleAction::Increment, 1);
	let decrement = step(AccessibleAction::Decrement, -1);
	let on_key_down = Rc::clone(&on_change);
	let on_key_up = Rc::clone(&on_change);
	let area =
		PointerArea { bounds: setup.track_bounds, is_dragging: setup.is_dragging };
	let on_drag =
		move |view: &mut V, position: Point<f32>, is_final, cx: &mut Context<V>| {
			#[expect(
				clippy::cast_possible_truncation,
				reason = "The position is inside the small range of the slider."
			)]
			let offset = (position.x * (maximum - minimum) as f32).round() as i32;
			on_change(view, minimum + offset, is_final, cx);
		};
	let (press, capture) = pointer_area(area, on_drag_start, on_drag, window, cx);
	let track = Control::new(setup.id, Role::Slider, setup.label, |track| {
		press(decrement(increment(track)))
			.aria_numeric_value(f64::from(value))
			.aria_min_numeric_value(f64::from(minimum))
			.aria_max_numeric_value(f64::from(maximum))
			.aria_numeric_value_step(1.0)
			.flex_1()
			.h(theme::SEGMENT_HEIGHT)
			.flex()
			.items_center()
			.cursor_pointer()
			.child(slider_track(fraction).w_full())
			.on_key_down(cx.listener(move |view, event: &KeyDownEvent, _, cx| {
				if let Some(changed) = value_after(event.keystroke.key.as_str()) {
					cx.stop_propagation();
					on_key_down(view, changed, false, cx);
				}
			}))
			.on_key_up(cx.listener(move |view, event: &KeyUpEvent, _, cx| {
				if value_after(event.keystroke.key.as_str()).is_some() {
					on_key_up(view, value, true, cx);
				}
			}))
	})
	.focus_part(move |is_focused| slider_thumb(fraction, is_focused));
	div().flex().flex_1().min_w_0().child(track).children(capture)
}

pub struct PointerArea {
	pub bounds: Rc<Cell<Bounds<Pixels>>>,
	pub is_dragging: bool,
}

type Decorate = Box<dyn FnOnce(Stateful<Div>) -> Stateful<Div>>;

/// Follows a drag that starts in an element. The first result makes the element react
/// to the press, and the second one follows the pointer over the whole window. The
/// position goes from 0 to 1 on each axis.
pub fn pointer_area<V: 'static>(
	area: PointerArea,
	on_drag_start: impl Fn(&mut V, &mut Context<V>) + 'static,
	on_drag: impl Fn(&mut V, Point<f32>, bool, &mut Context<V>) + 'static,
	window: &Window,
	cx: &Context<V>,
) -> (Decorate, Option<AnyElement>) {
	let on_drag = Rc::new(on_drag);
	let bounds_for_layout = Rc::clone(&area.bounds);
	let bounds_for_press = Rc::clone(&area.bounds);
	let on_press = Rc::clone(&on_drag);
	let press_listener =
		cx.listener(move |view, event: &MouseDownEvent, _, cx: &mut Context<V>| {
			on_drag_start(view, cx);
			on_press(
				view,
				position_in(event.position, bounds_for_press.get()),
				false,
				cx,
			);
		});
	let decorate = move |element: Stateful<Div>| {
		element.on_mouse_down(MouseButton::Left, press_listener).child(
			canvas(move |bounds, _, _| bounds_for_layout.set(bounds), |_, (), _, _| {})
				.absolute()
				.top_0()
				.left_0()
				.size_full(),
		)
	};
	let capture = area.is_dragging.then(|| {
		let bounds_for_move = Rc::clone(&area.bounds);
		let bounds_for_release = area.bounds;
		let on_release = Rc::clone(&on_drag);
		float_over_window(
			pointer_layer(window)
				.on_mouse_move(cx.listener(
					move |view, event: &MouseMoveEvent, _, cx| {
						// A release outside the window ends the drag on the next move.
						let is_released =
							event.pressed_button != Some(MouseButton::Left);
						let position =
							position_in(event.position, bounds_for_move.get());
						on_drag(view, position, is_released, cx);
					},
				))
				.on_mouse_up(
					MouseButton::Left,
					cx.listener(move |view, event: &MouseUpEvent, _, cx| {
						let position =
							position_in(event.position, bounds_for_release.get());
						on_release(view, position, true, cx);
					}),
				),
		)
	});
	(Box::new(decorate), capture)
}

fn slider_track(fraction: f32) -> Div {
	div()
		.h(theme::SLIDER_TRACK_HEIGHT)
		.rounded(theme::RADIUS)
		.bg(theme::control_border())
		.child(
			div()
				.h_full()
				.w(relative(fraction))
				.rounded(theme::RADIUS)
				.bg(theme::accent()),
		)
}

fn slider_thumb(fraction: f32, is_focused: bool) -> Div {
	div()
		.absolute()
		.left(relative(fraction))
		.ml(-theme::SLIDER_THUMB_WIDTH / 2.0)
		.w(theme::SLIDER_THUMB_WIDTH)
		.h(theme::SLIDER_THUMB_HEIGHT)
		.rounded(theme::RADIUS)
		.bg(if is_focused { theme::accent() } else { theme::text() })
		.when(is_focused, |thumb| thumb.border_1().border_color(theme::focus_border()))
}

fn position_in(position: Point<Pixels>, bounds: Bounds<Pixels>) -> Point<f32> {
	let share = |offset: Pixels, length: Pixels| {
		if length <= px(0.0) { 0.0 } else { (offset / length).clamp(0.0, 1.0) }
	};
	point(
		share(position.x - bounds.origin.x, bounds.size.width),
		share(position.y - bounds.origin.y, bounds.size.height),
	)
}
