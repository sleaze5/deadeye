use deadeye::crosshair::Color;
use deadeye::hsv::Hsv;
use gpui::{
	Context, Div, KeyDownEvent, KeyUpEvent, Point, Rgba, Role, SharedString, Window,
	div, linear_color_stop, linear_gradient, prelude::*, relative, rgb,
};

use super::controls::{PointerArea, pointer_area, row, text_tooltip};
use super::fields::ColorField;
use super::keyboard::Control;
use super::value_field::ValueField;
use super::{SettingsWindow, theme};

const PRESETS: [(&str, Color); 8] = [
	("White", Color::WHITE),
	("Black", Color::BLACK),
	("Red", Color::new(0xFF, 0x00, 0x00)),
	("Orange", Color::new(0xFF, 0x80, 0x00)),
	("Yellow", Color::new(0xFF, 0xFF, 0x00)),
	("Green", Color::new(0x00, 0xFF, 0x00)),
	("Cyan", Color::new(0x00, 0xFF, 0xFF)),
	("Magenta", Color::new(0xFF, 0x00, 0xFF)),
];
/// The hues at the ends of the parts of the hue strip, because a gradient has only two
/// colors.
const HUE_STOPS: [u32; 7] = [
	0xFF_00_00, 0xFF_FF_00, 0x00_FF_00, 0x00_FF_FF, 0x00_00_FF, 0xFF_00_FF, 0xFF_00_00,
];
const FULL_CIRCLE_DEGREES: f32 = 360.0;
const KEY_STEP: f32 = 0.02;
/// Right and up in degrees, as CSS counts them.
const TO_RIGHT: f32 = 90.0;
const TO_BOTTOM: f32 = 180.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PickerPart {
	SaturationAndValue,
	Hue,
}

/// The open color picker. It keeps the hue, which a gray color does not have.
pub(super) struct ColorPicker {
	field: ColorField,
	hsv: Hsv,
	dragged_part: Option<PickerPart>,
}

impl SettingsWindow {
	pub(super) fn render_color_rows(
		&mut self,
		field: ColorField,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let color = field.get(&self.state.crosshair);
		let is_open = self.is_picker_open(field);
		let swatch = Control::new(
			SharedString::from(format!("{field:?}-swatch")),
			Role::ColorWell,
			field.label(),
			|swatch| {
				swatch
					.aria_value(color.to_string())
					.aria_expanded(is_open)
					.flex_none()
					.w(theme::SWATCH_WIDTH)
					.h(theme::CONTROL_HEIGHT)
					.rounded(theme::RADIUS)
					.border_1()
					.border_color(if is_open {
						theme::accent()
					} else {
						theme::control_border()
					})
					.bg(to_rgba(color))
					.cursor_pointer()
					.tooltip(text_tooltip(if is_open {
						"Close the color picker"
					} else {
						"Open the color picker"
					}))
			},
		)
		.on_click(cx.listener(move |settings_window, _, _, cx| {
			settings_window.toggle_picker(field, cx);
		}));
		let value = self.render_value_field(ValueField::Color(field), cx);
		div()
			.flex()
			.flex_col()
			.gap_2()
			.child(row("Color", swatch).child(value))
			.when(is_open, |rows| rows.child(self.render_picker(field, window, cx)))
	}

	fn is_picker_open(&self, field: ColorField) -> bool {
		self.color_picker.as_ref().is_some_and(|picker| picker.field == field)
	}

	fn toggle_picker(&mut self, field: ColorField, cx: &mut Context<Self>) {
		self.color_picker = if self.is_picker_open(field) {
			None
		} else {
			let hsv = Hsv::from(field.get(&self.state.crosshair));
			Some(ColorPicker { field, hsv, dragged_part: None })
		};
		cx.notify();
	}

	fn render_picker(
		&mut self,
		field: ColorField,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let color = field.get(&self.state.crosshair);
		div()
			.flex()
			.flex_col()
			.gap_2()
			.child(self.render_color_area(field, window, cx))
			.child(self.render_hue_strip(field, window, cx))
			.child(div().flex().flex_wrap().gap_1().children(PRESETS.map(
				|(name, preset)| {
					let id = SharedString::from(format!("{field:?}-preset-{name}"));
					Control::new(id, Role::Button, name, |swatch| {
						swatch
							.aria_selected(preset == color)
							.size(theme::PRESET_SIZE)
							.rounded(theme::RADIUS)
							.border_1()
							.border_color(if preset == color {
								theme::accent()
							} else {
								theme::control_border()
							})
							.bg(to_rgba(preset))
							.cursor_pointer()
							.tooltip(text_tooltip(name))
					})
					.on_click(cx.listener(
						move |settings_window, _, _, cx| {
							settings_window.pick_color(field, preset, cx);
						},
					))
				},
			)))
	}

	/// The saturation grows to the right, and the brightness grows to the top.
	fn render_color_area(
		&mut self,
		field: ColorField,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let hsv = self.picker_hsv(field);
		let pure_hue = Hsv { saturation: 1.0, value: 1.0, ..hsv };
		let white_to_clear = linear_gradient(
			TO_RIGHT,
			linear_color_stop(gpui::white(), 0.0),
			linear_color_stop(gpui::white().opacity(0.0), 1.0),
		);
		let clear_to_black = linear_gradient(
			TO_BOTTOM,
			linear_color_stop(gpui::black().opacity(0.0), 0.0),
			linear_color_stop(gpui::black(), 1.0),
		);
		let id = SharedString::from(format!("{field:?}-area"));
		let (press, capture) = pointer_area(
			self.picker_area(PickerPart::SaturationAndValue, &id),
			|settings_window: &mut Self, _| {
				settings_window.start_picker_drag(PickerPart::SaturationAndValue);
			},
			|settings_window, position: Point<f32>, is_final, cx| {
				let change = |hsv: &mut Hsv| {
					hsv.saturation = position.x;
					hsv.value = 1.0 - position.y;
				};
				settings_window.change_picker(change, is_final, cx);
			},
			window,
			cx,
		);
		let area =
			Control::new(id, Role::Slider, "Saturation and brightness", |area| {
				press(area)
					.aria_value(format!(
						"Saturation {:.0}%, brightness {:.0}%",
						hsv.saturation * 100.0,
						hsv.value * 100.0
					))
					.w_full()
					.h(theme::COLOR_AREA_HEIGHT)
					.rounded(theme::RADIUS)
					.border_1()
					.border_color(theme::control_border())
					.bg(to_rgba(pure_hue.into()))
					.cursor_crosshair()
					.child(div().absolute().inset_0().bg(white_to_clear))
					.child(div().absolute().inset_0().bg(clear_to_black))
					.child(color_mark(hsv))
					.on_key_down(cx.listener(
						|settings_window, event: &KeyDownEvent, _, cx| {
							let (right, up) = match event.keystroke.key.as_str() {
								"left" => (-KEY_STEP, 0.0),
								"right" => (KEY_STEP, 0.0),
								"up" => (0.0, KEY_STEP),
								"down" => (0.0, -KEY_STEP),
								_ => return,
							};
							cx.stop_propagation();
							let change = |hsv: &mut Hsv| {
								hsv.saturation =
									(hsv.saturation + right).clamp(0.0, 1.0);
								hsv.value = (hsv.value + up).clamp(0.0, 1.0);
							};
							settings_window.change_picker(change, false, cx);
						},
					))
					.on_key_up(cx.listener(|settings_window, _: &KeyUpEvent, _, cx| {
						settings_window.change_picker(|_| {}, true, cx);
					}))
			});
		div().child(area).children(capture)
	}

	fn render_hue_strip(
		&mut self,
		field: ColorField,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let hue_degrees = self.picker_hsv(field).hue_degrees;
		let id = SharedString::from(format!("{field:?}-hue"));
		let (press, capture) = pointer_area(
			self.picker_area(PickerPart::Hue, &id),
			|settings_window: &mut Self, _| {
				settings_window.start_picker_drag(PickerPart::Hue);
			},
			|settings_window, position: Point<f32>, is_final, cx| {
				let change =
					|hsv: &mut Hsv| hsv.hue_degrees = position.x * FULL_CIRCLE_DEGREES;
				settings_window.change_picker(change, is_final, cx);
			},
			window,
			cx,
		);
		let strip = Control::new(id, Role::Slider, "Hue", |strip| {
			press(strip)
				.aria_numeric_value(f64::from(hue_degrees))
				.aria_min_numeric_value(0.0)
				.aria_max_numeric_value(f64::from(FULL_CIRCLE_DEGREES))
				.flex()
				.w_full()
				.h(theme::HUE_STRIP_HEIGHT)
				.border_1()
				.border_color(theme::control_border())
				.cursor_pointer()
				.children(HUE_STOPS.array_windows().map(|[start, end]| {
					div().flex_1().h_full().bg(linear_gradient(
						TO_RIGHT,
						linear_color_stop(rgb(*start), 0.0),
						linear_color_stop(rgb(*end), 1.0),
					))
				}))
				.child(hue_mark(hue_degrees))
				.on_key_down(cx.listener(
					|settings_window, event: &KeyDownEvent, _, cx| {
						let change = match event.keystroke.key.as_str() {
							"left" | "down" => -KEY_STEP,
							"right" | "up" => KEY_STEP,
							_ => return,
						};
						cx.stop_propagation();
						let change = |hsv: &mut Hsv| {
							hsv.hue_degrees = (hsv.hue_degrees
								+ change * FULL_CIRCLE_DEGREES)
								.rem_euclid(FULL_CIRCLE_DEGREES);
						};
						settings_window.change_picker(change, false, cx);
					},
				))
				.on_key_up(cx.listener(|settings_window, _: &KeyUpEvent, _, cx| {
					settings_window.change_picker(|_| {}, true, cx);
				}))
		});
		div().child(strip).children(capture)
	}

	fn picker_area(&mut self, part: PickerPart, id: &SharedString) -> PointerArea {
		PointerArea {
			bounds: self.track_bounds(id.clone().into()),
			is_dragging: self
				.color_picker
				.as_ref()
				.is_some_and(|picker| picker.dragged_part == Some(part)),
		}
	}

	fn start_picker_drag(&mut self, part: PickerPart) {
		if let Some(picker) = &mut self.color_picker {
			picker.dragged_part = Some(part);
		}
	}

	/// Follows a color that another control changed.
	fn picker_hsv(&mut self, field: ColorField) -> Hsv {
		let color = field.get(&self.state.crosshair);
		let Some(picker) = &mut self.color_picker else {
			return color.into();
		};
		if Color::from(picker.hsv) != color {
			picker.hsv = color.into();
		}
		picker.hsv
	}

	fn change_picker(
		&mut self,
		change: impl FnOnce(&mut Hsv),
		is_final: bool,
		cx: &mut Context<Self>,
	) {
		let Some(picker) = &mut self.color_picker else {
			return;
		};
		if is_final {
			picker.dragged_part = None;
		}
		change(&mut picker.hsv);
		let mut crosshair = self.state.crosshair;
		picker.field.set(&mut crosshair, picker.hsv.into());
		self.edit_crosshair(crosshair, is_final, cx);
	}

	fn pick_color(&mut self, field: ColorField, color: Color, cx: &mut Context<Self>) {
		let mut crosshair = self.state.crosshair;
		field.set(&mut crosshair, color);
		self.edit_crosshair(crosshair, true, cx);
	}
}

fn color_mark(hsv: Hsv) -> Div {
	div()
		.absolute()
		.left(relative(hsv.saturation))
		.top(relative(1.0 - hsv.value))
		.ml(-theme::COLOR_MARK_SIZE / 2.0)
		.mt(-theme::COLOR_MARK_SIZE / 2.0)
		.size(theme::COLOR_MARK_SIZE)
		.rounded_full()
		.border_2()
		.border_color(gpui::black())
		.child(div().size_full().rounded_full().border_2().border_color(gpui::white()))
}

fn hue_mark(hue_degrees: f32) -> Div {
	div()
		.absolute()
		.top_0()
		.left(relative(hue_degrees / FULL_CIRCLE_DEGREES))
		.ml(-theme::HUE_MARK_WIDTH / 2.0)
		.w(theme::HUE_MARK_WIDTH)
		.h_full()
		.bg(gpui::white())
		.border_1()
		.border_color(gpui::black())
}

fn to_rgba(color: Color) -> Rgba {
	rgb(u32::from_be_bytes([0, color.red, color.green, color.blue]))
}
