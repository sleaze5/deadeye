use deadeye::crosshair::{Bars, Color, Crosshair, Offset, Shape};
use gpui::{AnyElement, Context, Div, Rgba, Role, SharedString, Window, div, prelude::*};

use super::assets::Icon;
use super::color_picker::to_rgba;
use super::controls::{button, choice, heading, icon, row, switch, wide_row};
use super::fields::{ColorField, NumberField, Part};
use super::keyboard::Control;
use super::{SettingsWindow, theme};

const SHAPES: [(Shape, &str); 2] =
	[(Shape::Rounded, "Rounded"), (Shape::Sharp, "Sharp")];
type SideSlot = fn(&mut Bars) -> &mut bool;
const SIDES: [(&str, SideSlot); 4] = [
	("Top bar", |bars| &mut bars.has_top),
	("Bottom bar", |bars| &mut bars.has_bottom),
	("Left bar", |bars| &mut bars.has_left),
	("Right bar", |bars| &mut bars.has_right),
];
/// The left, top, width, and height of each bar in the picture of a side.
const SIDE_PICTURE: [[f32; 4]; 4] = [
	[0.75, 0.125, 0.25, 0.5625],
	[0.75, 1.0625, 0.25, 0.5625],
	[0.125, 0.75, 0.5625, 0.25],
	[1.0625, 0.75, 0.5625, 0.25],
];
const SIDE_PICTURE_SIZE: f32 = 1.75;
const OTHER_SIDE_OPACITY: f32 = 0.3;

/// A part of the crosshair. One section is open, and the others show a summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Section {
	Bars,
	Dot,
	Outline,
	Position,
}

impl Section {
	const ALL: [Self; 4] = [Self::Bars, Self::Dot, Self::Outline, Self::Position];

	fn title(self) -> &'static str {
		match self {
			Self::Bars => "Bars",
			Self::Dot => "Dot",
			Self::Outline => "Outline",
			Self::Position => "Position",
		}
	}
}

impl SettingsWindow {
	/// The settings of the crosshair. The sections after the open one stay at the
	/// bottom.
	pub(super) fn render_sections(
		&mut self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Vec<AnyElement> {
		let mut elements = Vec::new();
		for section in Section::ALL {
			if section == self.open_section {
				elements
					.push(self.render_section(section, window, cx).into_any_element());
				elements.push(div().flex_1().into_any_element());
			} else {
				elements.push(self.render_fold(section, cx).into_any_element());
			}
		}
		elements
	}

	fn render_section(
		&mut self,
		section: Section,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let trailing = match section {
			Section::Bars => {
				Some(self.render_part_switch(Part::Bars, cx).into_any_element())
			},
			Section::Dot => {
				Some(self.render_part_switch(Part::Dot, cx).into_any_element())
			},
			Section::Outline => None,
			Section::Position => self.render_center_button(cx),
		};
		let header = div()
			.flex()
			.items_center()
			.justify_between()
			.min_h(theme::CONTROL_HEIGHT)
			.child(heading(section.title()))
			.children(trailing);
		let content = match section {
			Section::Bars => self.render_part(Part::Bars, window, cx),
			Section::Dot => self.render_part(Part::Dot, window, cx),
			Section::Outline => div()
				.flex()
				.flex_col()
				.gap_6()
				.child(self.render_outline(Part::Bars, window, cx))
				.child(self.render_outline(Part::Dot, window, cx)),
			Section::Position => self.render_position(window, cx),
		};
		div().flex().flex_none().flex_col().gap_2().py_1().child(header).child(content)
	}

	/// A closed section with a summary of its settings.
	fn render_fold(&self, section: Section, cx: &mut Context<Self>) -> Control {
		let (colors, summary) = self.summarize(section);
		let title = section.title();
		Control::new(title, Role::Button, title, |fold| {
			fold.aria_expanded(false)
				.aria_description(summary.clone())
				.flex()
				.flex_none()
				.items_center()
				.gap_2()
				.h(theme::FOLD_HEIGHT)
				.px_4()
				.rounded(theme::RADIUS)
				.bg(theme::surface())
				.hover(|fold| fold.bg(theme::control()))
				.cursor_pointer()
				.child(
					div()
						.flex_1()
						.min_w_0()
						.font_weight(theme::WEIGHT_STRONG)
						.child(title),
				)
				.children(colors.into_iter().map(|color| {
					div()
						.flex_none()
						.size(theme::SMALL_SWATCH_SIZE)
						.rounded(theme::SMALL_SWATCH_SIZE * 0.5)
						.bg(to_rgba(color))
				}))
				.child(div().flex_none().text_color(theme::text_muted()).child(summary))
				.child(icon(Icon::ChevronDown, theme::ICON_SIZE, theme::text_muted()))
		})
		.on_click(cx.listener(move |settings_window, _, _, cx| {
			settings_window.open_section = section;
			settings_window.color_picker = None;
			settings_window.inspector_scroll.set_offset(gpui::Point::default());
			cx.notify();
		}))
	}

	fn summarize(&self, section: Section) -> (Vec<Color>, SharedString) {
		let crosshair = self.state.crosshair;
		let (bars, dot) = (crosshair.bars, crosshair.dot);
		let part = |is_shown: bool, color: Color, size_px: i32| {
			if is_shown {
				(vec![color], format!("{size_px} px").into())
			} else {
				(Vec::new(), "Off".into())
			}
		};
		match section {
			Section::Bars => part(bars.is_shown, bars.color, bars.length_px),
			Section::Dot => part(dot.is_shown, dot.color, dot.size_px),
			Section::Outline => summarize_outlines(&crosshair),
			Section::Position => {
				let Offset { x_px, y_px } = crosshair.offset;
				let summary = if crosshair.offset == Offset::default() {
					"Centered".into()
				} else {
					format!("{x_px}, {y_px} px").into()
				};
				(Vec::new(), summary)
			},
		}
	}

	fn render_part(
		&mut self,
		part: Part,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let settings = settings_list();
		if !part.is_shown(&self.state.crosshair) {
			return settings;
		}
		let numbers: &[NumberField] = match part {
			Part::Bars => {
				&[NumberField::Length, NumberField::Thickness, NumberField::Gap]
			},
			Part::Dot => &[NumberField::Size],
		};
		let mut rows = Vec::new();
		for field in numbers.iter().copied().chain([NumberField::Opacity(part)]) {
			rows.push(self.render_number(field, window, cx));
		}
		settings
			.children(rows)
			.child(self.render_color(ColorField::Fill(part), window, cx))
			.child(self.render_shape(part, cx))
			.when(part == Part::Bars, |settings| settings.child(self.render_sides(cx)))
	}

	fn render_part_switch(&self, part: Part, cx: &mut Context<Self>) -> Control {
		let is_shown = part.is_shown(&self.state.crosshair);
		let (id, label) = match part {
			Part::Bars => ("bars-switch", "Show the bars"),
			Part::Dot => ("dot-switch", "Show the dot"),
		};
		switch(id, label, is_shown).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				part.show(&mut crosshair, !is_shown);
				settings_window.edit_crosshair(crosshair, true, cx);
			},
		))
	}

	fn render_shape(&self, part: Part, cx: &mut Context<Self>) -> Div {
		let selected = part.shape(&self.state.crosshair);
		let choices = SHAPES.map(|(shape, label)| {
			let id = SharedString::from(format!("{part:?}-{label}"));
			let picture = move |color: Rgba| {
				div()
					.flex()
					.items_center()
					.gap_2()
					.child(
						div()
							.w(theme::ICON_SIZE)
							.h(theme::ICON_SIZE * 0.5)
							.when(shape == Shape::Rounded, |bar| {
								bar.rounded(theme::ICON_SIZE * 0.25)
							})
							.bg(color),
					)
					.child(label)
			};
			choice(id, Role::RadioButton, label, shape == selected, picture).on_click(
				cx.listener(move |settings_window, _, _, cx| {
					let mut crosshair = settings_window.state.crosshair;
					part.set_shape(&mut crosshair, shape);
					settings_window.edit_crosshair(crosshair, true, cx);
				}),
			)
		});
		row("Corners", choices_row().children(choices))
	}

	fn render_sides(&self, cx: &mut Context<Self>) -> Div {
		let mut bars = self.state.crosshair.bars;
		let mut index = 0;
		let choices = SIDES.map(|(label, slot)| {
			let is_shown = *slot(&mut bars);
			let side = index;
			index += 1;
			choice(label, Role::Switch, label, is_shown, move |color| {
				side_picture(side, color)
			})
			.on_click(cx.listener(move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				*slot(&mut crosshair.bars) = !is_shown;
				settings_window.edit_crosshair(crosshair, true, cx);
			}))
		});
		row("Sides", choices_row().children(choices))
	}

	fn render_outline(
		&mut self,
		part: Part,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let mut crosshair = self.state.crosshair;
		let is_shown = part.outline(&mut crosshair).is_shown;
		let (id, label, title) = match part {
			Part::Bars => {
				("bars-outline", "Show the outline of the bars", "Around the bars")
			},
			Part::Dot => {
				("dot-outline", "Show the outline of the dot", "Around the dot")
			},
		};
		let show = switch(id, label, is_shown).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				part.outline(&mut crosshair).is_shown = !is_shown;
				settings_window.edit_crosshair(crosshair, true, cx);
			},
		));
		let settings = settings_list().child(wide_row(title, show));
		if !is_shown {
			return settings;
		}
		settings
			.child(self.render_number(NumberField::OutlineThickness(part), window, cx))
			.child(self.render_number(NumberField::OutlineOpacity(part), window, cx))
			.child(self.render_color(ColorField::Outline(part), window, cx))
	}

	fn render_center_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
		let is_centered = self.state.crosshair.offset == Offset::default();
		(!is_centered).then(|| {
			button("center", "Center")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					let crosshair = Crosshair {
						offset: Offset::default(),
						..settings_window.state.crosshair
					};
					settings_window.edit_crosshair(crosshair, true, cx);
				}))
				.into_any_element()
		})
	}
}

fn summarize_outlines(crosshair: &Crosshair) -> (Vec<Color>, SharedString) {
	let (bars, dot) = (crosshair.bars, crosshair.dot);
	let shown: Vec<_> = [(bars.is_shown, bars.outline), (dot.is_shown, dot.outline)]
		.into_iter()
		.filter_map(|(is_part_shown, outline)| {
			(is_part_shown && outline.is_shown).then_some(outline)
		})
		.collect();
	let mut colors: Vec<Color> = shown.iter().map(|outline| outline.color).collect();
	colors.dedup();
	let mut widths: Vec<String> =
		shown.iter().map(|outline| outline.thickness_px.to_string()).collect();
	widths.dedup();
	let summary = if widths.is_empty() {
		"Off".into()
	} else {
		format!("{} px", widths.join(" and ")).into()
	};
	(colors, summary)
}

fn settings_list() -> Div {
	div().flex().flex_col().gap_4()
}

fn choices_row() -> Div {
	div().flex().flex_1().min_w_0().gap_2()
}

/// The four bars, with one of them in full color.
fn side_picture(side: usize, color: Rgba) -> Div {
	let mut index = 0;
	div().relative().size(gpui::rems(SIDE_PICTURE_SIZE)).children(SIDE_PICTURE.map(
		|[left, top, width, height]| {
			let is_side = index == side;
			index += 1;
			div()
				.absolute()
				.left(gpui::rems(left))
				.top(gpui::rems(top))
				.w(gpui::rems(width))
				.h(gpui::rems(height))
				.rounded(gpui::rems(width.min(height) / 2.0))
				.bg(color)
				.when(!is_side, |bar| bar.opacity(OTHER_SIDE_OPACITY))
		},
	))
}
