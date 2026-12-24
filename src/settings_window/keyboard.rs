use gpui::{
	AbsoluteLength, App, Bounds, ClickEvent, Div, ElementId, FocusHandle, Global,
	IntoElement, Pixels, RenderOnce, Role, ScrollHandle, SharedString, Stateful,
	Window, canvas, div, prelude::*, px,
};

use super::theme;

const REVEAL_MARGIN: Pixels = px(16.0);
const FOCUS_RING_WIDTH: Pixels = px(2.0);
/// Leaves a gap of one pixel between the control and its ring.
const FOCUS_RING_DISTANCE: Pixels = px(5.0);

pub struct KeyboardNavigation {
	is_focus_visible: bool,
	should_reveal_focus: bool,
	scrolls: Vec<ScrollHandle>,
}

impl Global for KeyboardNavigation {}

impl KeyboardNavigation {
	/// The scroll areas keep the focused control in view.
	pub fn new(scrolls: Vec<ScrollHandle>) -> Self {
		Self { is_focus_visible: false, should_reveal_focus: false, scrolls }
	}

	/// The scroll area that shows a part with this clip.
	fn scroll_of(&self, clip: Bounds<Pixels>) -> Option<&ScrollHandle> {
		self.scrolls.iter().find(|scroll| {
			let bounds = scroll.bounds();
			(bounds.top(), bounds.bottom()) == (clip.top(), clip.bottom())
				&& (bounds.left(), bounds.right()) == (clip.left(), clip.right())
		})
	}

	pub fn show_focus(&mut self) {
		self.is_focus_visible = true;
		self.should_reveal_focus = true;
	}

	pub fn hide_focus(&mut self) {
		self.is_focus_visible = false;
	}
}

/// An element that takes the keyboard focus and has a name for screen readers.
#[derive(IntoElement)]
pub struct Control {
	id: ElementId,
	element: Stateful<Div>,
	focus_part: Option<Box<dyn FnOnce(bool) -> Div>>,
}

impl Control {
	pub fn new(
		id: impl Into<ElementId>,
		role: Role,
		label: impl Into<SharedString>,
		build: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
	) -> Self {
		let id = id.into();
		let element = div().id(id.clone()).role(role).aria_label(label).relative();
		Self { element: build(element), id, focus_part: None }
	}

	/// Shows the focus on a part of the control, such as the thumb of a slider.
	pub fn focus_part(mut self, part: impl FnOnce(bool) -> Div + 'static) -> Self {
		self.focus_part = Some(Box::new(part));
		self
	}

	pub fn on_click(
		mut self,
		listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
	) -> Self {
		self.element = self.element.on_click(listener);
		self
	}
}

impl RenderOnce for Control {
	fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
		let focus = window
			.use_keyed_state(self.id, cx, |_, cx| cx.focus_handle().tab_stop(true))
			.read(cx)
			.clone();
		let is_focus_visible = focus.is_focused(window)
			&& cx.global::<KeyboardNavigation>().is_focus_visible;
		let mut element = self.element;
		let radius = element.style().corner_radii.top_left.unwrap_or_default();
		let has_focus_part = self.focus_part.is_some();
		element
			.track_focus(&focus)
			.when(is_focus_visible, |control| control.opacity(1.0))
			.children(self.focus_part.map(|part| part(is_focus_visible)))
			.when(is_focus_visible && !has_focus_part, |control| {
				control.child(focus_ring(radius, window))
			})
			.child(reveal_when_focused(focus))
	}
}

/// A white ring with a dark edge, which stands out on every background of the stage.
pub fn focus_ring(radius: AbsoluteLength, window: &Window) -> Div {
	let radius = radius.to_pixels(window.rem_size());
	div()
		.absolute()
		.inset(-FOCUS_RING_DISTANCE)
		.rounded(radius + FOCUS_RING_DISTANCE)
		.border(FOCUS_RING_WIDTH)
		.border_color(theme::window_background())
		.child(
			div()
				.size_full()
				.rounded(radius + FOCUS_RING_DISTANCE - FOCUS_RING_WIDTH)
				.border(FOCUS_RING_WIDTH)
				.border_color(theme::text()),
		)
}

fn reveal_when_focused(focus: FocusHandle) -> impl IntoElement {
	canvas(
		move |control_bounds, window, cx| {
			if !focus.is_focused(window)
				|| !cx.global::<KeyboardNavigation>().should_reveal_focus
			{
				return;
			}
			let clip = window.content_mask().bounds;
			let navigation = cx.global_mut::<KeyboardNavigation>();
			navigation.should_reveal_focus = false;
			let Some(scroll) = navigation.scroll_of(clip) else {
				return;
			};
			let visible_bounds = scroll.bounds();
			let mut offset = scroll.offset();
			let space_above =
				control_bounds.top() - REVEAL_MARGIN - visible_bounds.top();
			let space_below =
				visible_bounds.bottom() - control_bounds.bottom() - REVEAL_MARGIN;
			if space_above < px(0.0) {
				offset.y = (offset.y - space_above).min(px(0.0));
			} else if space_below < px(0.0) {
				offset.y += space_below;
			} else {
				return;
			}
			scroll.set_offset(offset);
			window.on_next_frame(|window, _| window.refresh());
		},
		|_, (), _, _| {},
	)
	.absolute()
	.top_0()
	.left_0()
	.size_full()
}
