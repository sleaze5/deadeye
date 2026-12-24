use deadeye::crosshair::Color;
use deadeye::hsv::Hsv;
use gpui::{
	Context, Div, KeyDownEvent, KeyUpEvent, Point, Rems, Rgba, Role, SharedString,
	Stateful, Window, div, linear_color_stop, linear_gradient, prelude::*, relative,
	rgb,
};

use super::assets::Icon;
use super::controls::{PointerArea, icon, pointer_area, text_tooltip, wide_row};
use super::fields::ColorField;
use super::keyboard::{Control, focus_ring};
use super::rail::selection_ring;
use super::value_field::ValueField;
use super::{SettingsWindow, theme};

/// Bright colors that no game scene has much of.
const FILL_PRESETS: [(&str, Color); 6] = [
	("Pink", Color::new(0xFF, 0x6B, 0xAE)),
	("White", Color::WHITE),
	("Cyan", Color::new(0x00, 0xE5, 0xFF)),
	("Green", Color::new(0x46, 0xFF, 0x6B)),
	("Yellow", Color::new(0xFF, 0xE1, 0x4D)),
	("Red", Color::new(0xFF, 0x4A, 0x2B)),
];
const OUTLINE_PRESETS: [(&str, Color); 6] = [
	("Black", Color::BLACK),
	FILL_PRESETS[1],
	FILL_PRESETS[2],
	FILL_PRESETS[3],
	FILL_PRESETS[4],
	FILL_PRESETS[5],
];
/// The hues at the ends of the parts of the hue strip, because a gradient has only two
/// colors.
const HUE_STOPS: [u32; 7] = [
	0xFF_00_00, 0xFF_FF_00, 0x00_FF_00, 0x00_FF_FF, 0x00_00_FF, 0xFF_00_FF, 0xFF_00_00,
];
/// The mark stays inside the strip, as the thumb of a slider does.
const HUE_INSET: Rems = Rems(theme::SLIDER_THUMB_SIZE.0 / 2.0);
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
	/// The presets and a swatch that opens the color picker.
	pub(super) fn render_color(
		&mut self,
		field: ColorField,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let color = field.get(&self.state.crosshair);
		let is_open = self.is_picker_open(field);
		let presets = match field {
			ColorField::Fill(_) => FILL_PRESETS,
			ColorField::Outline(_) => OUTLINE_PRESETS,
		};
		let is_preset = presets.iter().any(|(_, preset)| *preset == color);
		let ring = || {
			let radius = (theme::SWATCH_SIZE * 0.5).to_pixels(window.rem_size());
			selection_ring(radius, theme::text())
		};
		let preset_swatches = presets.map(|(name, preset)| {
			let id = SharedString::from(format!("{field:?}-preset-{name}"));
			let is_selected = preset == color;
			Control::new(id, Role::RadioButton, name, |control| {
				swatch(control, to_rgba(preset))
					.aria_selected(is_selected)
					.tooltip(text_tooltip(name))
					.when(is_selected, |swatch| swatch.child(ring()))
			})
			.on_click(cx.listener(move |settings_window, _, _, cx| {
				settings_window.pick_color(field, preset, cx);
			}))
		});
		let own_background = if is_preset { theme::control() } else { to_rgba(color) };
		let own_color = Control::new(
			SharedString::from(format!("{field:?}-swatch")),
			Role::ColorWell,
			field.label(),
			|control| {
				swatch(control, own_background)
					.aria_value(color.to_string())
					.aria_expanded(is_open)
					.tooltip(text_tooltip(if is_open {
						"Close the color picker"
					} else {
						"Select another color"
					}))
					.when(!is_preset, |swatch| swatch.child(ring()))
					.child(icon(
						Icon::Edit,
						theme::ICON_SIZE,
						legible_on(own_background),
					))
			},
		)
		.on_click(cx.listener(move |settings_window, _, _, cx| {
			settings_window.toggle_picker(field, cx);
		}));
		div()
			.flex()
			.flex_col()
			.gap_4()
			.child(
				div()
					.id(field.label())
					.role(Role::RadioGroup)
					.aria_label(field.label())
					.flex()
					.justify_between()
					.px_1()
					.py_1()
					.children(preset_swatches)
					.child(own_color),
			)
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
		div()
			.flex()
			.flex_col()
			.gap_3()
			.child(self.render_color_area(field, window, cx))
			.child(self.render_hue_strip(field, window, cx))
			.child(wide_row(
				div().text_color(theme::text_muted()).child("Color code"),
				self.render_value_at_edge(ValueField::Color(field), cx),
			))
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
					.bg(to_rgba(pure_hue.into()))
					.cursor_crosshair()
					.child(
						div()
							.absolute()
							.inset_0()
							.rounded(theme::RADIUS)
							.bg(white_to_clear),
					)
					.child(
						div()
							.absolute()
							.inset_0()
							.rounded(theme::RADIUS)
							.bg(clear_to_black),
					)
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
				.items_center()
				.w_full()
				.h(theme::SLIDER_HEIGHT)
				.cursor_pointer()
				.child(hue_track())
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
		})
		.focus_part({
			let ring = focus_ring((theme::SLIDER_THUMB_SIZE * 0.5).into(), window);
			move |is_focused| hue_mark(hue_degrees, is_focused.then_some(ring))
		});
		div().child(strip).children(capture)
	}

	fn picker_area(&mut self, part: PickerPart, id: &SharedString) -> PointerArea {
		PointerArea {
			bounds: self.track_bounds(id.clone().into()),
			inset: match part {
				PickerPart::SaturationAndValue => gpui::rems(0.0),
				PickerPart::Hue => HUE_INSET,
			},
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

fn swatch(control: Stateful<Div>, color: Rgba) -> Stateful<Div> {
	control
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.size(theme::SWATCH_SIZE)
		.rounded(theme::SWATCH_SIZE * 0.5)
		.bg(color)
		.cursor_pointer()
}

fn color_mark(hsv: Hsv) -> Div {
	let radius = theme::COLOR_MARK_SIZE * 0.5;
	div()
		.absolute()
		.left(relative(hsv.saturation))
		.top(relative(1.0 - hsv.value))
		.ml(-radius)
		.mt(-radius)
		.size(theme::COLOR_MARK_SIZE)
		.rounded(radius)
		.border_color(theme::thumb())
		.border(theme::RING_WIDTH)
		.shadow_md()
}

/// The round ends keep the color of the ends of the strip.
fn hue_track() -> Div {
	let radius = theme::SLIDER_TRACK_HEIGHT * 0.5;
	let end = || div().flex_none().w(HUE_INSET).h_full().bg(rgb(HUE_STOPS[0]));
	div()
		.flex()
		.w_full()
		.h(theme::SLIDER_TRACK_HEIGHT)
		.child(end().rounded_l(radius))
		.children(HUE_STOPS.array_windows().map(|[start, end]| {
			div().flex_1().h_full().bg(linear_gradient(
				TO_RIGHT,
				linear_color_stop(rgb(*start), 0.0),
				linear_color_stop(rgb(*end), 1.0),
			))
		}))
		.child(end().rounded_r(radius))
}

fn hue_mark(hue_degrees: f32, focus_ring: Option<Div>) -> Div {
	let hue = Hsv { hue_degrees, saturation: 1.0, value: 1.0 };
	let mark = div()
		.absolute()
		.left(relative(hue_degrees / FULL_CIRCLE_DEGREES))
		.ml(-HUE_INSET)
		.size(theme::SLIDER_THUMB_SIZE)
		.rounded(HUE_INSET)
		.bg(to_rgba(hue.into()))
		.border_color(theme::thumb())
		.border(theme::RING_WIDTH)
		.shadow_md()
		.children(focus_ring);
	div().absolute().top_0().bottom_0().left(HUE_INSET).right(HUE_INSET).child(mark)
}

/// Dark or light, whichever stands out on the color.
fn legible_on(color: Rgba) -> Rgba {
	let brightness = 0.3 * color.r + 0.59 * color.g + 0.11 * color.b;
	if brightness > 0.5 { theme::text_on_accent() } else { theme::text() }
}

pub(super) fn to_rgba(color: Color) -> Rgba {
	rgb(u32::from_be_bytes([0, color.red, color.green, color.blue]))
}
