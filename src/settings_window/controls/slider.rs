use std::cell::Cell;
use std::rc::Rc;

use gpui::{
	AccessibleAction, AnyElement, Bounds, Context, Div, ElementId, Entity,
	KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
	MouseUpEvent, Pixels, Point, Rems, Role, SharedString, Stateful, Window, canvas,
	div, point, prelude::*, px, relative,
};

use super::{float_over_window, pointer_layer};
use crate::settings_window::keyboard::{Control, focus_ring};
use crate::settings_window::theme;

const PAGE_SHARE: i32 = 10;
/// The thumb stays inside the track, so its center keeps this distance from the ends.
const THUMB_INSET: Rems = Rems(theme::SLIDER_THUMB_SIZE.0 / 2.0);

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
	let area = PointerArea {
		bounds: setup.track_bounds,
		inset: THUMB_INSET,
		is_dragging: setup.is_dragging,
	};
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
			.w_full()
			.h(theme::SLIDER_HEIGHT)
			.flex()
			.items_center()
			.cursor_pointer()
			.child(slider_track(fraction))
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
	.focus_part({
		let thumb_radius = theme::SLIDER_THUMB_SIZE * 0.5;
		let ring = focus_ring(thumb_radius.into(), window);
		move |is_focused| slider_thumb(fraction, is_focused.then_some(ring))
	});
	div().child(track).children(capture)
}

pub struct PointerArea {
	pub bounds: Rc<Cell<Bounds<Pixels>>>,
	/// The space at the left and right that is past the ends of the values.
	pub inset: Rems,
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
	let inset = area.inset;
	let decorate = move |element: Stateful<Div>| {
		element.on_mouse_down(MouseButton::Left, press_listener).child(
			canvas(move |bounds, _, _| bounds_for_layout.set(bounds), |_, (), _, _| {})
				.absolute()
				.top_0()
				.bottom_0()
				.left(inset)
				.right(inset),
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
	let radius = theme::SLIDER_TRACK_HEIGHT * 0.5;
	div()
		.relative()
		.w_full()
		.h(theme::SLIDER_TRACK_HEIGHT)
		.px(THUMB_INSET)
		.rounded(radius)
		.bg(theme::control())
		.child(
			div().relative().size_full().child(
				div()
					.absolute()
					.top_0()
					.bottom_0()
					.left(-THUMB_INSET)
					.right(relative(1.0 - fraction))
					.rounded(radius)
					.bg(theme::accent()),
			),
		)
}

fn slider_thumb(fraction: f32, focus_ring: Option<Div>) -> Div {
	let thumb = div()
		.absolute()
		.left(relative(fraction))
		.ml(-THUMB_INSET)
		.size(theme::SLIDER_THUMB_SIZE)
		.rounded(THUMB_INSET)
		.bg(theme::thumb())
		.shadow_md()
		.children(focus_ring);
	div()
		.absolute()
		.top_0()
		.bottom_0()
		.left(THUMB_INSET)
		.right(THUMB_INSET)
		.child(thumb)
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
