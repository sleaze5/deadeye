use std::rc::Rc;

use deadeye::crosshair::{Color, Crosshair};
use gpui::{
	AccessibleAction, AnyElement, ClickEvent, Context, CursorStyle, Div, ElementId,
	KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, Pixels, Point, Role,
	SharedString, Stateful, Window, div, prelude::*, px, relative,
};

use super::assets::Icon;
use super::controls::{follow_drag, icon, measure_bounds, row, text_tooltip};
use super::fields::{ColorField, NumberField};
use super::keyboard::Control;
use super::text_field::caret;
use super::{SettingsWindow, theme};

const SHIFT_STEP: i32 = 10;
/// The share of the range that Page Up and Page Down move.
const PAGE_SHARE: i32 = 10;
/// A shorter move of the pointer is a click.
const DRAG_THRESHOLD: Pixels = px(3.0);
/// The pointer moves this far for one step in a field that shows no range.
const DRAG_STEP_WIDTH: Pixels = px(3.0);
/// Shows Reset while the pointer is on the property.
const NUMBER_GROUP: &str = "number";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ValueField {
	Number(NumberField),
	Color(ColorField),
}

impl ValueField {
	fn text(self, crosshair: &Crosshair) -> String {
		match self {
			Self::Number(field) => field.get(crosshair).to_string(),
			Self::Color(field) => {
				field.get(crosshair).to_string().trim_start_matches('#').to_owned()
			},
		}
	}

	fn accepts(self, character: char) -> bool {
		match self {
			Self::Number(_) => character.is_ascii_digit() || character == '-',
			Self::Color(_) => character.is_ascii_hexdigit() || character == '#',
		}
	}

	/// The crosshair with the typed value, or `None` if the text is not a value.
	fn apply(self, text: &str, mut crosshair: Crosshair) -> Option<Crosshair> {
		match self {
			Self::Number(field) => field.set(&mut crosshair, text.parse().ok()?),
			Self::Color(field) => {
				field.set(&mut crosshair, text.parse::<Color>().ok()?);
			},
		}
		Some(crosshair)
	}
}

pub(super) struct ValueEdit {
	field: ValueField,
	text: String,
	is_replacing: bool,
}

/// A press on a number, which becomes a drag when the pointer moves.
pub(super) struct NumberDrag {
	field: NumberField,
	start_x: Pixels,
	start_value: i32,
	step_width: Pixels,
	has_moved: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NumberLook {
	/// Shows where the value is in its range.
	Filled,
	Named(&'static str),
	/// The end of a field that also shows a color.
	Joined,
}

impl SettingsWindow {
	pub(super) fn render_number(
		&mut self,
		field: NumberField,
		cx: &mut Context<Self>,
	) -> Div {
		let default = field.get(&Crosshair::default());
		let action = format!("Reset to {default}{}", field.unit());
		let is_default = field.get(&self.state.crosshair) == default;
		let reset = (!is_default).then(|| {
			reset_button(element_id(field, "reset"), action).on_click(cx.listener(
				move |settings_window, _, _, cx| {
					settings_window.set_number(field, default, true, cx);
				},
			))
		});
		let is_active = self.active_number == Some(field);
		row(
			property_label(field.label(), is_active, reset),
			self.render_number_field(field, NumberLook::Filled, cx),
		)
		.group(NUMBER_GROUP)
	}

	pub(super) fn render_offset(&mut self, cx: &mut Context<Self>) -> Div {
		let fields = [NumberField::HorizontalOffset, NumberField::VerticalOffset];
		let is_centered =
			fields.iter().all(|field| field.get(&self.state.crosshair) == 0);
		let center = (!is_centered).then(|| {
			reset_button("center".into(), "Center".to_owned()).on_click(cx.listener(
				move |settings_window, _, _, cx| {
					let mut crosshair = settings_window.state.crosshair;
					for field in fields {
						field.set(&mut crosshair, 0);
					}
					settings_window.edit_crosshair(crosshair, true, cx);
				},
			))
		});
		let is_active = fields.iter().any(|field| self.active_number == Some(*field));
		let [horizontal, vertical] = fields
			.map(|field| (field, NumberLook::Named(field.label())))
			.map(|(field, look)| self.render_number_field(field, look, cx));
		row(
			property_label("Offset", is_active, center),
			div().flex().flex_1().min_w_0().gap_1p5().child(horizontal).child(vertical),
		)
		.group(NUMBER_GROUP)
	}

	pub(super) fn render_opacity(
		&mut self,
		field: NumberField,
		cx: &mut Context<Self>,
	) -> Control {
		self.render_number_field(field, NumberLook::Joined, cx)
	}

	fn render_number_field(
		&mut self,
		field: NumberField,
		look: NumberLook,
		cx: &mut Context<Self>,
	) -> Control {
		let value = field.get(&self.state.crosshair);
		let (minimum, maximum) = field.range().into_inner();
		let is_active = self.active_number == Some(field);
		let is_editing = self.is_editing(ValueField::Number(field));
		let id = element_id(field, "value");
		let bounds = self.track_bounds(id.clone());
		let bounds_for_press = Rc::clone(&bounds);
		let entity = cx.entity();
		let step = |change: i32| {
			let entity = entity.clone();
			move |_: Option<&_>, _: &mut Window, cx: &mut gpui::App| {
				entity.update(cx, |settings_window, cx| {
					settings_window.set_number(field, value + change, true, cx);
				});
			}
		};
		let content = self.render_number_content(field, look, is_active);
		let control =
			Control::new(id, Role::SpinButton, field.full_label(), |control| {
				control
					.aria_numeric_value(f64::from(value))
					.aria_min_numeric_value(f64::from(minimum))
					.aria_max_numeric_value(f64::from(maximum))
					.aria_numeric_value_step(1.0)
					.on_a11y_action(AccessibleAction::Increment, step(1))
					.on_a11y_action(AccessibleAction::Decrement, step(-1))
					.flex()
					.items_center()
					.min_w_0()
					.px_2()
					.cursor(if is_editing {
						CursorStyle::IBeam
					} else {
						CursorStyle::ResizeLeftRight
					})
					.map(|control| number_frame(control, look, is_active))
					.child(measure_bounds(bounds))
					.when(look == NumberLook::Filled, |control| {
						let share =
							(value - minimum) as f32 / (maximum - minimum) as f32;
						control.child(range_fill(share, is_active))
					})
					.when_some(look.name(), |control, name| {
						control.child(
							div()
								.font_weight(theme::WEIGHT_TEXT)
								.text_color(theme::text_low())
								.child(name),
						)
					})
					.child(content)
					.on_mouse_down(
						MouseButton::Left,
						cx.listener(
							move |settings_window, event: &MouseDownEvent, _, cx| {
								let step_width = if look == NumberLook::Filled {
									let width = bounds_for_press.get().size.width;
									width / (maximum - minimum) as f32
								} else {
									DRAG_STEP_WIDTH
								};
								settings_window
									.press_number(field, event, step_width, cx);
							},
						),
					)
					.on_key_down(cx.listener(
						move |settings_window, event: &KeyDownEvent, _, cx| {
							let field = ValueField::Number(field);
							settings_window.follow_value_key(field, event, cx);
						},
					))
					.on_key_up(cx.listener(
						move |settings_window, event: &KeyUpEvent, _, cx| {
							// All steps of one long press are one step of Undo.
							let value = field.get(&settings_window.state.crosshair);
							if step_after(field, value, &event.keystroke).is_some() {
								settings_window.set_number(field, value, true, cx);
							}
						},
					))
			});
		let control =
			if look == NumberLook::Joined { control.focus_inside() } else { control };
		let control = if is_active { control.without_focus_ring() } else { control };
		control.on_click(cx.listener(
			move |settings_window, event: &ClickEvent, _, cx| {
				// Enter already started or ended the edit when it was pressed.
				if !event.is_keyboard() {
					settings_window.follow_number_drag(event.position(), true, cx);
				}
			},
		))
	}

	fn render_number_content(
		&self,
		field: NumberField,
		look: NumberLook,
		is_active: bool,
	) -> Div {
		let unit_color =
			if is_active { theme::text_on_accent_surface() } else { theme::text_low() };
		div()
			.relative()
			.flex()
			.flex_1()
			.min_w_0()
			.items_center()
			.justify_end()
			.child(self.render_value(ValueField::Number(field)))
			.child(match look {
				NumberLook::Joined => div().child(field.unit()),
				_ => div()
					.pl_1()
					.font_weight(theme::WEIGHT_TEXT)
					.text_color(unit_color)
					.child(field.unit().trim_start()),
			})
	}

	pub(super) fn render_color_code(
		&self,
		field: ColorField,
		cx: &Context<Self>,
	) -> Control {
		let value_field = ValueField::Color(field);
		let is_editing = self.is_editing(value_field);
		let id = SharedString::from(format!("{field:?}-value"));
		let label = format!("Code of the {}", field.label().to_lowercase());
		let control = Control::new(id, Role::TextInput, label, |control| {
			control
				.aria_value(value_field.text(&self.state.crosshair))
				.flex()
				.flex_1()
				.min_w_0()
				.items_center()
				.h_full()
				.px_1p5()
				.cursor_text()
				.child(self.render_value(value_field))
				.on_key_down(cx.listener(
					move |settings_window, event: &KeyDownEvent, _, cx| {
						settings_window.follow_value_key(value_field, event, cx);
					},
				))
		})
		.focus_inside();
		let control = if is_editing { control.without_focus_ring() } else { control };
		control.on_click(cx.listener(
			move |settings_window, event: &ClickEvent, _, cx| {
				if !event.is_keyboard() && !is_editing {
					settings_window.start_value_edit(value_field, cx);
				}
			},
		))
	}

	/// The value, or the text that the user types instead.
	fn render_value(&self, field: ValueField) -> Div {
		let Some(edit) = self.value_edit.as_ref().filter(|edit| edit.field == field)
		else {
			return div().truncate().child(field.text(&self.state.crosshair));
		};
		div()
			.flex()
			.items_center()
			.child(
				div()
					.when(edit.is_replacing, |text| text.bg(theme::accent_surface()))
					.child(edit.text.clone()),
			)
			.child(caret())
	}

	pub(super) fn is_editing(&self, field: ValueField) -> bool {
		self.value_edit.as_ref().is_some_and(|edit| edit.field == field)
	}

	fn press_number(
		&mut self,
		field: NumberField,
		event: &MouseDownEvent,
		step_width: Pixels,
		cx: &mut Context<Self>,
	) {
		self.active_number = Some(field);
		self.number_drag = Some(NumberDrag {
			field,
			start_x: event.position.x,
			start_value: field.get(&self.state.crosshair),
			step_width,
			has_moved: false,
		});
		cx.notify();
	}

	/// A press without a move starts to edit the text of the number.
	fn follow_number_drag(
		&mut self,
		position: Point<Pixels>,
		is_released: bool,
		cx: &mut Context<Self>,
	) {
		let Some(drag) = &mut self.number_drag else {
			return;
		};
		let distance = position.x - drag.start_x;
		drag.has_moved |= distance.abs() > DRAG_THRESHOLD;
		let field = drag.field;
		if drag.has_moved {
			#[expect(
				clippy::cast_possible_truncation,
				reason = "A window is less than a million steps wide."
			)]
			let change = (distance / drag.step_width).round() as i32;
			let value = drag.start_value + change;
			if is_released {
				self.number_drag = None;
				self.active_number = None;
			}
			self.set_number(field, value, is_released, cx);
		} else if is_released {
			self.number_drag = None;
			self.start_value_edit(ValueField::Number(field), cx);
		}
	}

	pub(super) fn is_dragging_number(&self) -> bool {
		self.number_drag.is_some()
	}

	/// Follows the drag of a number outside its field.
	pub(super) fn render_number_drag(
		&self,
		window: &Window,
		cx: &Context<Self>,
	) -> Option<AnyElement> {
		self.is_dragging_number().then(|| {
			follow_drag(
				CursorStyle::ResizeLeftRight,
				|settings_window: &mut Self, position, is_released, cx| {
					settings_window.follow_number_drag(position, is_released, cx);
				},
				window,
				cx,
			)
		})
	}

	fn start_value_edit(&mut self, field: ValueField, cx: &mut Context<Self>) {
		self.commit_value_edit(cx);
		let text = field.text(&self.state.crosshair);
		self.value_edit = Some(ValueEdit { field, text, is_replacing: true });
		self.active_number = match field {
			ValueField::Number(number) => Some(number),
			ValueField::Color(_) => None,
		};
		cx.notify();
	}

	/// Keeps the old value if the typed text is not a value.
	pub(super) fn commit_value_edit(&mut self, cx: &mut Context<Self>) {
		self.active_number = None;
		let Some(edit) = self.value_edit.take() else {
			return;
		};
		if let Some(crosshair) = edit.field.apply(&edit.text, self.state.crosshair) {
			self.edit_crosshair(crosshair, true, cx);
		}
	}

	fn follow_value_key(
		&mut self,
		field: ValueField,
		event: &KeyDownEvent,
		cx: &mut Context<Self>,
	) {
		let keystroke = &event.keystroke;
		let modifiers = keystroke.modifiers;
		let is_editing = self.is_editing(field);
		match keystroke.key.as_str() {
			"enter" if is_editing => self.commit_value_edit(cx),
			"enter" => self.start_value_edit(field, cx),
			"escape" if is_editing => {
				self.value_edit = None;
				self.active_number = None;
			},
			"backspace" | "delete" if is_editing => {
				if let Some(edit) = &mut self.value_edit {
					if edit.is_replacing {
						edit.text.clear();
					} else {
						edit.text.pop();
					}
					edit.is_replacing = false;
				}
			},
			"v" if modifiers.control => {
				let Some(pasted) =
					cx.read_from_clipboard().and_then(|contents| contents.text())
				else {
					return;
				};
				self.type_into_value(field, &pasted, cx);
			},
			"c" if modifiers.control => {
				let text = field.text(&self.state.crosshair);
				cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
			},
			_ => {
				if let ValueField::Number(number) = field {
					self.follow_step_key(number, event, cx);
				}
				let typed = keystroke.key_char.as_deref().unwrap_or_default();
				let is_value = !typed.is_empty()
					&& typed.chars().all(|character| field.accepts(character));
				if modifiers.control || modifiers.alt || !is_value {
					return;
				}
				self.type_into_value(field, typed, cx);
			},
		}
		cx.stop_propagation();
		cx.notify();
	}

	/// Moves the number when the key is an arrow, Home, End, Page Up, or Page Down.
	fn follow_step_key(
		&mut self,
		field: NumberField,
		event: &KeyDownEvent,
		cx: &mut Context<Self>,
	) {
		let value = field.get(&self.state.crosshair);
		if let Some(changed) = step_after(field, value, &event.keystroke) {
			self.commit_value_edit(cx);
			self.active_number = Some(field);
			self.set_number(field, changed, false, cx);
			cx.stop_propagation();
		}
	}

	fn type_into_value(
		&mut self,
		field: ValueField,
		typed: &str,
		cx: &mut Context<Self>,
	) {
		if !self.is_editing(field) {
			self.start_value_edit(field, cx);
		}
		if let Some(edit) = &mut self.value_edit {
			if edit.is_replacing {
				edit.text.clear();
				edit.is_replacing = false;
			}
			edit.text.extend(typed.chars().filter(|typed| field.accepts(*typed)));
		}
	}

	fn set_number(
		&mut self,
		field: NumberField,
		value: i32,
		is_final: bool,
		cx: &mut Context<Self>,
	) {
		let mut crosshair = self.state.crosshair;
		field.set(&mut crosshair, value);
		self.edit_crosshair(crosshair, is_final, cx);
	}
}

impl NumberLook {
	fn name(self) -> Option<&'static str> {
		match self {
			Self::Named(name) => Some(name),
			_ => None,
		}
	}
}

/// The value after an arrow, Home, End, Page Up, or Page Down.
fn step_after(
	field: NumberField,
	value: i32,
	keystroke: &gpui::Keystroke,
) -> Option<i32> {
	let (minimum, maximum) = field.range().into_inner();
	let step = if keystroke.modifiers.shift { SHIFT_STEP } else { 1 };
	let page = ((maximum - minimum) / PAGE_SHARE).max(1);
	Some(match keystroke.key.as_str() {
		"left" | "down" => value - step,
		"right" | "up" => value + step,
		"pagedown" => value - page,
		"pageup" => value + page,
		"home" => minimum,
		"end" => maximum,
		_ => return None,
	})
}

/// The name of a property, which is bright while the user changes it.
pub(super) fn property_label(
	label: &'static str,
	is_active: bool,
	reset: Option<Control>,
) -> Div {
	let color = if is_active { theme::text() } else { theme::text_muted() };
	div()
		.flex()
		.items_center()
		.justify_between()
		.text_color(color)
		.child(label)
		.children(reset)
}

fn reset_button(id: ElementId, action: String) -> Control {
	Control::new(id, Role::Button, action.clone(), |reset| {
		reset
			.flex()
			.flex_none()
			.items_center()
			.justify_center()
			.size(theme::RESET_SIZE)
			.rounded(theme::RADIUS)
			.opacity(0.0)
			.group_hover(NUMBER_GROUP, |reset| reset.opacity(1.0))
			.hover(|reset| reset.bg(theme::row_pressed()))
			.cursor_pointer()
			.tooltip(text_tooltip(action))
			.child(icon(Icon::Reset, theme::SMALL_ICON_SIZE, theme::text_muted()))
	})
	.focus_inside()
}

/// The box of a field. It is in the accent color while the user changes the value.
pub(super) fn field_frame<E: Styled + InteractiveElement>(
	element: E,
	is_active: bool,
) -> E {
	let (border, border_hover) = if is_active {
		(theme::accent(), theme::accent())
	} else {
		(theme::field_border(), theme::field_border_hover())
	};
	element
		.h(theme::CONTROL_HEIGHT)
		.border_1()
		.border_color(border)
		.rounded(theme::RADIUS)
		.bg(theme::field())
		.hover(|frame| frame.border_color(border_hover))
}

fn range_fill(share: f32, is_active: bool) -> Div {
	let (fill, handle) = if is_active {
		(theme::accent_surface(), theme::accent())
	} else {
		(theme::field_fill(), theme::field_handle())
	};
	div()
		.absolute()
		.top_0()
		.bottom_0()
		.left_0()
		.w(relative(share))
		.min_w(theme::FIELD_HANDLE_WIDTH)
		.border_r(theme::FIELD_HANDLE_WIDTH)
		.border_color(handle)
		.rounded_l(theme::RADIUS_SMALL)
		.bg(fill)
}

fn element_id(field: NumberField, part: &str) -> ElementId {
	SharedString::from(format!("{field:?}-{part}")).into()
}

fn number_frame(
	control: Stateful<Div>,
	look: NumberLook,
	is_active: bool,
) -> Stateful<Div> {
	match look {
		NumberLook::Joined => control
			.flex_none()
			.w(theme::OPACITY_WIDTH)
			.h_full()
			.border_l_1()
			.border_color(theme::field_border())
			.when(is_active, |control| control.bg(theme::accent_surface())),
		_ => field_frame(control, is_active).flex_1().font_weight(theme::WEIGHT_STRONG),
	}
}
