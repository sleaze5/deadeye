use deadeye::crosshair::{Bars, Outline, Shape};
use gpui::{
	Context, Div, Rgba, Role, SharedString, Transformation, Window, div, percentage,
	prelude::*,
};

use super::assets::Icon;
use super::controls::{
	heading, icon, option_button, options_row, row, subheading, switch, wide_row,
};
use super::fields::{ColorField, NumberField, Part};
use super::value_field::property_label;
use super::{SettingsWindow, theme};

const SHAPES: [(Shape, &str, Icon); 2] = [
	(Shape::Rounded, "Rounded", Icon::RoundedCorner),
	(Shape::Sharp, "Sharp", Icon::SharpCorner),
];
const DIRECTIONS: [(bool, &str, Icon); 2] =
	[(false, "Straight", Icon::Bars), (true, "Angled", Icon::BarsAngled)];
type SideSlot = fn(&mut Bars) -> &mut bool;
/// Each bar with its name, its name when it is angled, and the quarter turns from the
/// top bar.
const SIDES: [(&str, &str, u8, SideSlot); 4] = [
	("Top bar", "Top right bar", 0, |bars| &mut bars.has_top),
	("Bottom bar", "Bottom left bar", 2, |bars| &mut bars.has_bottom),
	("Left bar", "Top left bar", 3, |bars| &mut bars.has_left),
	("Right bar", "Bottom right bar", 1, |bars| &mut bars.has_right),
];

impl SettingsWindow {
	/// All properties of the crosshair, from the most to the least used.
	pub(super) fn render_sections(
		&mut self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> [Div; 3] {
		[
			self.render_part(Part::Bars, window, cx),
			self.render_part(Part::Dot, window, cx),
			self.render_position(window, cx),
		]
	}

	fn render_part(
		&mut self,
		part: Part,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let is_shown = part.is_shown(&self.state.crosshair);
		let (title, id, label) = match part {
			Part::Bars => ("Bars", "bars-switch", "Show the bars"),
			Part::Dot => ("Dot", "dot-switch", "Show the dot"),
		};
		let show = switch(id, label, is_shown).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				part.show(&mut crosshair, !is_shown);
				settings_window.edit_crosshair(crosshair, true, cx);
			},
		));
		let section = section(wide_row(heading(title), show));
		if !is_shown {
			return section;
		}
		let numbers: &[NumberField] = match part {
			Part::Bars => {
				&[NumberField::Length, NumberField::Thickness, NumberField::Gap]
			},
			Part::Dot => &[NumberField::Size],
		};
		let numbers: Vec<Div> =
			numbers.iter().map(|field| self.render_number(*field, cx)).collect();
		section
			.children(numbers)
			.child(self.render_color(ColorField::Fill(part), window, cx))
			.child(self.render_number(NumberField::Opacity(part), cx))
			.child(self.render_shape(part, cx))
			.when(part == Part::Bars, |section| {
				section.child(self.render_directions(cx)).child(self.render_sides(cx))
			})
			.children(self.render_outline(part, window, cx))
	}

	fn render_shape(&self, part: Part, cx: &mut Context<Self>) -> Div {
		let selected = part.shape(&self.state.crosshair);
		let options = SHAPES.map(|(shape, label, corner)| {
			let id = SharedString::from(format!("{part:?}-{label}"));
			let content = move |color| named_picture(corner, label, color);
			option_button(id, Role::RadioButton, label, shape == selected, content)
				.on_click(cx.listener(move |settings_window, _, _, cx| {
					let mut crosshair = settings_window.state.crosshair;
					part.set_shape(&mut crosshair, shape);
					settings_window.edit_crosshair(crosshair, true, cx);
				}))
		});
		row(property_label("Corners", false, None), options_row().children(options))
	}

	fn render_directions(&self, cx: &mut Context<Self>) -> Div {
		let selected = self.state.crosshair.bars.is_angled;
		let options = DIRECTIONS.map(|(is_angled, label, picture)| {
			let content = move |color| named_picture(picture, label, color);
			let is_selected = is_angled == selected;
			option_button(label, Role::RadioButton, label, is_selected, content)
				.on_click(cx.listener(move |settings_window, _, _, cx| {
					let mut crosshair = settings_window.state.crosshair;
					crosshair.bars.is_angled = is_angled;
					settings_window.edit_crosshair(crosshair, true, cx);
				}))
		});
		row(property_label("Direction", false, None), options_row().children(options))
	}

	fn render_sides(&self, cx: &mut Context<Self>) -> Div {
		let mut bars = self.state.crosshair.bars;
		let options =
			SIDES.map(|(straight_label, angled_label, quarter_turns, slot)| {
				let is_shown = *slot(&mut bars);
				let (label, picture) = if bars.is_angled {
					(angled_label, Icon::BarAngled)
				} else {
					(straight_label, Icon::Bar)
				};
				let turn =
					Transformation::rotate(percentage(f32::from(quarter_turns) / 4.0));
				let content = move |color| {
					let picture = icon(picture, theme::ICON_SIZE, color);
					div().child(picture.with_transformation(turn))
				};
				option_button(straight_label, Role::Switch, label, is_shown, content)
					.on_click(cx.listener(move |settings_window, _, _, cx| {
						let mut crosshair = settings_window.state.crosshair;
						*slot(&mut crosshair.bars) = !is_shown;
						settings_window.edit_crosshair(crosshair, true, cx);
					}))
			});
		row(property_label("Sides", false, None), options_row().children(options))
	}

	/// The rows below the other properties of the part.
	fn render_outline(
		&mut self,
		part: Part,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Vec<Div> {
		let outline = part.outline(&self.state.crosshair);
		let (id, label) = match part {
			Part::Bars => ("bars-outline-switch", "Show the outline of the bars"),
			Part::Dot => ("dot-outline-switch", "Show the outline of the dot"),
		};
		let show = switch(id, label, outline.is_shown).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				let changed = Outline { is_shown: !outline.is_shown, ..outline };
				part.set_outline(&mut crosshair, changed);
				settings_window.edit_crosshair(crosshair, true, cx);
			},
		));
		let header = wide_row(subheading("Outline"), show)
			.mt_1()
			.pt_1()
			.border_t_1()
			.border_color(theme::separator());
		let mut rows = vec![header];
		if outline.is_shown {
			rows.push(self.render_number(NumberField::OutlineThickness(part), cx));
			rows.push(self.render_color(ColorField::Outline(part), window, cx));
			rows.push(self.render_number(NumberField::OutlineOpacity(part), cx));
		}
		rows
	}
}

fn named_picture(picture: Icon, label: &'static str, color: Rgba) -> Div {
	div()
		.flex()
		.items_center()
		.gap_1p5()
		.child(icon(picture, theme::SMALL_ICON_SIZE, color))
		.child(label)
}

/// A group of properties below its title.
pub(super) fn section(header: Div) -> Div {
	div()
		.flex()
		.flex_none()
		.flex_col()
		.gap(theme::PROPERTY_GAP)
		.px(theme::PANE_PADDING)
		.pt_1p5()
		.pb_3()
		.border_b_1()
		.border_color(theme::separator())
		.child(header.h(theme::SECTION_HEADER_HEIGHT))
}
