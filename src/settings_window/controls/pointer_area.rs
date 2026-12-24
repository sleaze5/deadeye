use std::cell::Cell;
use std::rc::Rc;

use gpui::{
	AnyElement, Bounds, ClickEvent, Context, CursorStyle, Div, MouseButton,
	MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Stateful, Window,
	canvas, point, prelude::*, px,
};

use super::{float_over_window, pointer_layer};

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
	let bounds_for_press = Rc::clone(&area.bounds);
	let bounds_for_click = Rc::clone(&area.bounds);
	let bounds_for_layout = Rc::clone(&area.bounds);
	let on_press = Rc::clone(&on_drag);
	let on_quick_click = Rc::clone(&on_drag);
	let press_listener =
		cx.listener(move |view, event: &MouseDownEvent, _, cx: &mut Context<V>| {
			on_drag_start(view, cx);
			let position = position_in(event.position, bounds_for_press.get());
			on_press(view, position, false, cx);
		});
	// The release of a quick click comes before the part that covers the window.
	let click_listener =
		cx.listener(move |view, event: &ClickEvent, _, cx: &mut Context<V>| {
			if !event.is_keyboard() {
				let position = position_in(event.position(), bounds_for_click.get());
				on_quick_click(view, position, true, cx);
			}
		});
	let decorate = move |element: Stateful<Div>| {
		element
			.on_mouse_down(MouseButton::Left, press_listener)
			.on_click(click_listener)
			.child(measure_bounds(bounds_for_layout))
	};
	let capture = area.is_dragging.then(|| {
		let bounds = area.bounds;
		follow_drag(
			CursorStyle::Arrow,
			move |view, position, is_released, cx| {
				on_drag(view, position_in(position, bounds.get()), is_released, cx);
			},
			window,
			cx,
		)
	});
	(Box::new(decorate), capture)
}

/// Keeps the bounds of its parent, which are known only after the layout.
pub fn measure_bounds(measured: Rc<Cell<Bounds<Pixels>>>) -> impl IntoElement {
	canvas(move |bounds, _, _| measured.set(bounds), |_, (), _, _| {})
		.absolute()
		.top_0()
		.left_0()
		.size_full()
}

/// Follows the pointer over the whole window until the button is up. The `bool` of
/// `on_move` is true then.
pub fn follow_drag<V: 'static>(
	cursor: CursorStyle,
	on_move: impl Fn(&mut V, Point<Pixels>, bool, &mut Context<V>) + 'static,
	window: &Window,
	cx: &Context<V>,
) -> AnyElement {
	let on_move = Rc::new(on_move);
	let on_release = Rc::clone(&on_move);
	float_over_window(
		pointer_layer(window)
			.cursor(cursor)
			.on_mouse_move(cx.listener(move |view, event: &MouseMoveEvent, _, cx| {
				// A release outside the window ends the drag on the next move.
				let is_released = event.pressed_button != Some(MouseButton::Left);
				on_move(view, event.position, is_released, cx);
			}))
			.on_mouse_up(
				MouseButton::Left,
				cx.listener(move |view, event: &MouseUpEvent, _, cx| {
					on_release(view, event.position, true, cx);
				}),
			),
	)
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
