use deadeye::crosshair::{Bars, Shape};
use gpui::{Context, Div, SharedString, Window, div, prelude::*};

use super::controls::{Panel, card, card_header, row, segmented, switch, toggle_button};
use super::fields::{ColorField, NumberField, Part};
use super::{SettingsWindow, icons, theme};

const SHAPES: [Shape; 2] = [Shape::Rounded, Shape::Sharp];
const SHAPE_LABELS: [&str; 2] = ["Rounded", "Sharp"];
type SideSlot = fn(&mut Bars) -> &mut bool;
const SIDES: [(&str, SideSlot); 4] = [
	("Top", |bars| &mut bars.has_top),
	("Bottom", |bars| &mut bars.has_bottom),
	("Left", |bars| &mut bars.has_left),
	("Right", |bars| &mut bars.has_right),
];

impl SettingsWindow {
	pub(super) fn render_bars(
		&mut self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Panel {
		let is_shown = self.state.crosshair.bars.is_shown;
		let panel = card(self.render_part_header(Part::Bars, "Bars", icons::BARS, cx));
		if !is_shown {
			return panel;
		}
		panel
			.child(self.render_sides(cx))
			.child(self.render_color_rows(ColorField::Fill(Part::Bars), window, cx))
			.child(self.render_number_row(NumberField::Length, window, cx))
			.child(self.render_number_row(NumberField::Thickness, window, cx))
			.child(self.render_number_row(NumberField::Gap, window, cx))
			.child(self.render_number_row(NumberField::Opacity(Part::Bars), window, cx))
			.child(self.render_shape(Part::Bars, cx))
			.child(self.render_outline(Part::Bars, window, cx))
	}

	pub(super) fn render_dot(
		&mut self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Panel {
		let is_shown = self.state.crosshair.dot.is_shown;
		let panel = card(self.render_part_header(Part::Dot, "Dot", icons::DOT, cx));
		if !is_shown {
			return panel;
		}
		panel
			.child(self.render_color_rows(ColorField::Fill(Part::Dot), window, cx))
			.child(self.render_number_row(NumberField::Size, window, cx))
			.child(self.render_number_row(NumberField::Opacity(Part::Dot), window, cx))
			.child(self.render_shape(Part::Dot, cx))
			.child(self.render_outline(Part::Dot, window, cx))
	}

	fn render_part_header(
		&self,
		part: Part,
		title: &'static str,
		glyph: &'static str,
		cx: &mut Context<Self>,
	) -> Div {
		let is_shown = part.is_shown(&self.state.crosshair);
		let id = SharedString::from(format!("{part:?}-switch"));
		let label = match part {
			Part::Bars => "Show the bars",
			Part::Dot => "Show the dot",
		};
		let show = switch(id, label, is_shown).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				part.show(&mut crosshair, !is_shown);
				settings_window.edit_crosshair(crosshair, true, cx);
			},
		));
		card_header(&self.icon_font, glyph, title, Some(show.into_any_element()))
	}

	fn render_sides(&self, cx: &mut Context<Self>) -> Div {
		let mut bars = self.state.crosshair.bars;
		row(
			"Sides",
			div().flex().flex_wrap().gap_1().children(SIDES.map(|(label, slot)| {
				let is_shown = *slot(&mut bars);
				toggle_button(
					SharedString::from(format!("side-{label}")),
					label,
					is_shown,
				)
				.on_click(cx.listener(
					move |settings_window, _, _, cx| {
						let mut crosshair = settings_window.state.crosshair;
						*slot(&mut crosshair.bars) = !is_shown;
						settings_window.edit_crosshair(crosshair, true, cx);
					},
				))
			})),
		)
	}

	fn render_shape(&self, part: Part, cx: &mut Context<Self>) -> Div {
		let shape = part.shape(&self.state.crosshair);
		row(
			"Shape",
			segmented(
				&format!("{part:?}-shape"),
				"Shape",
				&SHAPE_LABELS,
				SHAPES.iter().position(|option| *option == shape).unwrap_or_default(),
				move |settings_window: &mut Self, index, cx| {
					let mut crosshair = settings_window.state.crosshair;
					part.set_shape(&mut crosshair, SHAPES[index]);
					settings_window.edit_crosshair(crosshair, true, cx);
				},
				cx,
			),
		)
	}

	fn render_outline(
		&mut self,
		part: Part,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let mut crosshair = self.state.crosshair;
		let is_shown = part.outline(&mut crosshair).is_shown;
		let id = SharedString::from(format!("{part:?}-outline"));
		let label = match part {
			Part::Bars => "Show the outline of the bars",
			Part::Dot => "Show the outline of the dot",
		};
		let show = switch(id, label, is_shown).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				part.outline(&mut crosshair).is_shown = !is_shown;
				settings_window.edit_crosshair(crosshair, true, cx);
			},
		));
		let rows = div()
			.flex()
			.flex_col()
			.gap_2()
			.pt_2()
			.border_t_1()
			.border_color(theme::border())
			.child(row("Outline", show));
		if !is_shown {
			return rows;
		}
		rows.child(self.render_color_rows(ColorField::Outline(part), window, cx))
			.child(self.render_number_row(
				NumberField::OutlineThickness(part),
				window,
				cx,
			))
			.child(self.render_number_row(
				NumberField::OutlineOpacity(part),
				window,
				cx,
			))
	}
}
