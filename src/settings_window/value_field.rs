use deadeye::crosshair::{Color, Crosshair};
use gpui::{ClickEvent, Context, Div, KeyDownEvent, Role, SharedString, div, prelude::*};

use super::assets::Icon;
use super::controls::{SliderSetup, icon, icon_button, row, slider, text_tooltip};
use super::fields::{ColorField, NumberField};
use super::keyboard::Control;
use super::{SettingsWindow, theme};

const SHIFT_STEP: i32 = 10;
/// Shows Reset while the pointer is on the setting.
const NUMBER_GROUP: &str = "number";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ValueField {
	Number(NumberField),
	Color(ColorField),
}

impl ValueField {
	fn label(self) -> &'static str {
		match self {
			Self::Number(field) => field.full_label(),
			Self::Color(field) => field.label(),
		}
	}

	fn text(self, crosshair: &Crosshair) -> String {
		match self {
			Self::Number(field) => field.get(crosshair).to_string(),
			Self::Color(field) => field.get(crosshair).to_string(),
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

impl SettingsWindow {
	pub(super) fn render_number(
		&mut self,
		field: NumberField,
		window: &gpui::Window,
		cx: &mut Context<Self>,
	) -> Div {
		let value = field.get(&self.state.crosshair);
		let default = field.get(&Crosshair::default());
		let (minimum, maximum) = field.range().into_inner();
		let setup = SliderSetup {
			id: element_id(field, "slider"),
			label: field.full_label().into(),
			value,
			minimum,
			maximum,
			track_bounds: self.track_bounds(element_id(field, "slider")),
			is_dragging: self.dragged_number == Some(field),
		};
		let value_slider = slider(
			setup,
			move |settings_window: &mut Self, _| {
				settings_window.dragged_number = Some(field);
			},
			move |settings_window, value, is_final, cx| {
				if is_final {
					settings_window.dragged_number = None;
				}
				settings_window.set_number(field, value, is_final, cx);
			},
			window,
			cx,
		);
		let reset = (value != default).then(|| {
			let action = format!("Reset to {default}{}", field.unit());
			Control::new(
				element_id(field, "reset"),
				Role::Button,
				action.clone(),
				|reset| {
					reset
						.flex()
						.flex_none()
						.items_center()
						.justify_center()
						.size(theme::SLIDER_HEIGHT)
						.rounded(theme::RADIUS_SMALL)
						.opacity(0.0)
						.group_hover(NUMBER_GROUP, |reset| reset.opacity(1.0))
						.hover(|reset| reset.bg(theme::control()))
						.cursor_pointer()
						.tooltip(text_tooltip(action))
						.child(icon(
							Icon::Reset,
							theme::ICON_SIZE * 0.8,
							theme::text_muted(),
						))
				},
			)
			.on_click(cx.listener(move |settings_window, _, _, cx| {
				settings_window.set_number(field, default, true, cx);
			}))
		});
		let header = div()
			.flex()
			.items_center()
			.gap_1()
			.child(div().text_color(theme::text_muted()).child(field.label()))
			.children(reset)
			.child(div().flex_1())
			.child(self.render_value_at_edge(ValueField::Number(field), cx));
		div().group(NUMBER_GROUP).flex().flex_col().child(header).child(value_slider)
	}

	/// A field with buttons that move the value by one pixel.
	pub(super) fn render_nudge_row(
		&self,
		field: NumberField,
		actions: [&'static str; 2],
		cx: &mut Context<Self>,
	) -> Div {
		let nudge = |part, icon, action, change: i32| {
			icon_button(element_id(field, part), icon, action).on_click(cx.listener(
				move |settings_window, event: &ClickEvent, _, cx| {
					let step = if event.modifiers().shift { SHIFT_STEP } else { 1 };
					let value = field.get(&settings_window.state.crosshair);
					settings_window.set_number(field, value + change * step, true, cx);
				},
			))
		};
		let [lower, raise] = actions;
		row(
			field.label(),
			div()
				.flex()
				.flex_1()
				.items_center()
				.justify_between()
				.child(nudge("lower", Icon::Minimize, lower, -1))
				.child(self.render_value_field(ValueField::Number(field), cx))
				.child(nudge("raise", Icon::Add, raise, 1)),
		)
	}

	/// The padding of the field reaches past the edge, so that the value aligns.
	pub(super) fn render_value_at_edge(
		&self,
		field: ValueField,
		cx: &Context<Self>,
	) -> Div {
		div().flex_none().mr_neg_2().child(self.render_value_field(field, cx))
	}

	fn render_value_field(&self, field: ValueField, cx: &Context<Self>) -> Control {
		let edit = self.value_edit.as_ref().filter(|edit| edit.field == field);
		let is_editing = edit.is_some();
		let saved_text = field.text(&self.state.crosshair);
		let text = match edit {
			Some(edit) => format!("{}|", edit.text),
			None => saved_text.clone(),
		};
		let is_selected = edit.is_some_and(|edit| edit.is_replacing);
		let (width, unit) = match field {
			ValueField::Number(number) => (theme::VALUE_WIDTH, number.unit()),
			ValueField::Color(_) => (theme::COLOR_VALUE_WIDTH, ""),
		};
		let id = SharedString::from(format!("{field:?}-value"));
		Control::new(id, Role::TextInput, field.label(), |control| {
			control
				.aria_value(saved_text)
				.flex()
				.flex_none()
				.items_center()
				.justify_end()
				.when(is_editing, |control| control.bg(theme::control()))
				.hover(|control| control.bg(theme::control()))
				.min_w(width)
				.h(theme::SLIDER_HEIGHT)
				.px_2()
				.rounded(theme::RADIUS_SMALL)
				.cursor_text()
				.text_color(theme::text())
				.font_weight(theme::WEIGHT_STRONG)
				.child(
					div()
						.when(is_selected, |text| text.bg(theme::accent_surface()))
						.child(text),
				)
				.child(unit)
				.on_key_down(cx.listener(
					move |settings_window, event: &KeyDownEvent, _, cx| {
						if settings_window.follow_value_key(field, event, cx) {
							cx.stop_propagation();
							cx.notify();
						}
					},
				))
		})
		.on_click(cx.listener(
			move |settings_window, event: &ClickEvent, _, cx| {
				// Enter already started or ended the edit when it was pressed.
				if !event.is_keyboard() && !is_editing {
					settings_window.start_value_edit(field, cx);
				}
			},
		))
	}

	fn start_value_edit(&mut self, field: ValueField, cx: &mut Context<Self>) {
		self.commit_value_edit(cx);
		let text = field.text(&self.state.crosshair);
		self.value_edit = Some(ValueEdit { field, text, is_replacing: true });
		cx.notify();
	}

	/// Keeps the old value if the typed text is not a value.
	pub(super) fn commit_value_edit(&mut self, cx: &mut Context<Self>) {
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
	) -> bool {
		let keystroke = &event.keystroke;
		let modifiers = keystroke.modifiers;
		let is_editing =
			self.value_edit.as_ref().is_some_and(|edit| edit.field == field);
		match (keystroke.key.as_str(), field) {
			("enter", _) if is_editing => self.commit_value_edit(cx),
			("enter", _) => self.start_value_edit(field, cx),
			("escape", _) if is_editing => self.value_edit = None,
			(key @ ("up" | "down"), ValueField::Number(number)) => {
				self.commit_value_edit(cx);
				let step = if modifiers.shift { SHIFT_STEP } else { 1 };
				let change = if key == "up" { step } else { -step };
				let value = number.get(&self.state.crosshair);
				self.set_number(number, value + change, true, cx);
			},
			("backspace" | "delete", _) if is_editing => {
				if let Some(edit) = &mut self.value_edit {
					if edit.is_replacing {
						edit.text.clear();
					} else {
						edit.text.pop();
					}
					edit.is_replacing = false;
				}
			},
			("v", _) if modifiers.control => {
				let Some(pasted) =
					cx.read_from_clipboard().and_then(|contents| contents.text())
				else {
					return false;
				};
				self.type_into_value(field, &pasted, cx);
			},
			("c", _) if modifiers.control => {
				let text = field.text(&self.state.crosshair);
				cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
			},
			_ => {
				let typed = keystroke.key_char.as_deref().unwrap_or_default();
				let is_value = !typed.is_empty()
					&& typed.chars().all(|character| field.accepts(character));
				if modifiers.control || modifiers.alt || !is_value {
					return false;
				}
				self.type_into_value(field, typed, cx);
			},
		}
		true
	}

	fn type_into_value(
		&mut self,
		field: ValueField,
		typed: &str,
		cx: &mut Context<Self>,
	) {
		if self.value_edit.as_ref().is_none_or(|edit| edit.field != field) {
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

	pub(super) fn set_number(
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

fn element_id(field: NumberField, part: &str) -> gpui::ElementId {
	SharedString::from(format!("{field:?}-{part}")).into()
}
