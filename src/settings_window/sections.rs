use deadeye::crosshair::{Bars, Outline, Shape};
use gpui::{Context, Div, Rgba, Role, SharedString, Window, div, prelude::*, rems};

use super::assets::Icon;
use super::controls::{heading, icon, option_button, options_row, row, switch, wide_row};
use super::fields::{ColorField, NumberField, OutlineScope, Part};
use super::value_field::property_label;
use super::{SettingsWindow, theme};

const SHAPES: [(Shape, &str, Icon); 2] = [
	(Shape::Rounded, "Rounded", Icon::RoundedCorner),
	(Shape::Sharp, "Sharp", Icon::SharpCorner),
];
type SideSlot = fn(&mut Bars) -> &mut bool;
const SIDES: [(&str, SideSlot); 4] = [
	("Top bar", |bars| &mut bars.has_top),
	("Bottom bar", |bars| &mut bars.has_bottom),
	("Left bar", |bars| &mut bars.has_left),
	("Right bar", |bars| &mut bars.has_right),
];
/// The left, top, width, and height of each bar in the picture of a side.
const SIDE_PICTURE: [[f32; 4]; 4] = [
	[0.4375, 0.125, 0.125, 0.25],
	[0.4375, 0.625, 0.125, 0.25],
	[0.125, 0.4375, 0.25, 0.125],
	[0.625, 0.4375, 0.25, 0.125],
];
const OTHER_SIDE_OPACITY: f32 = 0.3;
const OUTLINE_SCOPES: [(OutlineScope, &str); 3] = [
	(OutlineScope::Both, "Both"),
	(OutlineScope::Bars, "Bars"),
	(OutlineScope::Dot, "Dot"),
];

impl SettingsWindow {
	/// All properties of the crosshair, from the most to the least used.
	pub(super) fn render_sections(
		&mut self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> [Div; 4] {
		[
			self.render_part(Part::Bars, window, cx),
			self.render_part(Part::Dot, window, cx),
			self.render_outline(window, cx),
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
			.when(part == Part::Bars, |section| section.child(self.render_sides(cx)))
	}

	fn render_shape(&self, part: Part, cx: &mut Context<Self>) -> Div {
		let selected = part.shape(&self.state.crosshair);
		let options = SHAPES.map(|(shape, label, corner)| {
			let id = SharedString::from(format!("{part:?}-{label}"));
			let picture = move |color: Rgba| {
				div()
					.flex()
					.items_center()
					.gap_1p5()
					.child(icon(corner, theme::SMALL_ICON_SIZE, color))
					.child(label)
			};
			option_button(id, Role::RadioButton, label, shape == selected, picture)
				.on_click(cx.listener(move |settings_window, _, _, cx| {
					let mut crosshair = settings_window.state.crosshair;
					part.set_shape(&mut crosshair, shape);
					settings_window.edit_crosshair(crosshair, true, cx);
				}))
		});
		row(property_label("Corners", false, None), options_row().children(options))
	}

	fn render_sides(&self, cx: &mut Context<Self>) -> Div {
		let mut bars = self.state.crosshair.bars;
		let mut index = 0;
		let options = SIDES.map(|(label, slot)| {
			let is_shown = *slot(&mut bars);
			let side = index;
			index += 1;
			option_button(label, Role::Switch, label, is_shown, move |color| {
				side_picture(side, color)
			})
			.on_click(cx.listener(move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				*slot(&mut crosshair.bars) = !is_shown;
				settings_window.edit_crosshair(crosshair, true, cx);
			}))
		});
		row(property_label("Sides", false, None), options_row().children(options))
	}

	/// The outlines that the section changes. Both can only change while they are equal.
	fn outline_scope(&self) -> OutlineScope {
		let crosshair = &self.state.crosshair;
		let is_equal = crosshair.bars.outline == crosshair.dot.outline;
		match self.outline_scope {
			OutlineScope::Both if !is_equal => OutlineScope::Bars,
			scope => scope,
		}
	}

	fn render_outline(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
		let scope = self.outline_scope();
		let outline = scope.get(&self.state.crosshair);
		let label = match scope {
			OutlineScope::Both => "Show the outlines",
			OutlineScope::Bars => "Show the outline of the bars",
			OutlineScope::Dot => "Show the outline of the dot",
		};
		let show = switch("outline-switch", label, outline.is_shown).on_click(
			cx.listener(move |settings_window, _, _, cx| {
				let mut crosshair = settings_window.state.crosshair;
				let changed = Outline { is_shown: !outline.is_shown, ..outline };
				scope.set(&mut crosshair, changed);
				settings_window.edit_crosshair(crosshair, true, cx);
			}),
		);
		let section = section(wide_row(heading("Outline"), show))
			.child(Self::render_outline_scopes(scope, cx));
		if !outline.is_shown {
			return section;
		}
		section
			.child(self.render_number(NumberField::OutlineThickness(scope), cx))
			.child(self.render_color(ColorField::Outline(scope), window, cx))
			.child(self.render_number(NumberField::OutlineOpacity(scope), cx))
	}

	fn render_outline_scopes(selected: OutlineScope, cx: &mut Context<Self>) -> Div {
		let options = OUTLINE_SCOPES.map(|(scope, label)| {
			let id = SharedString::from(format!("outline-{label}"));
			let content = move |_| div().child(label);
			option_button(id, Role::RadioButton, label, scope == selected, content)
				.on_click(cx.listener(move |settings_window, _, _, cx| {
					settings_window.select_outline(scope, cx);
				}))
		});
		row(property_label("Around", false, None), options_row().children(options))
	}

	/// The outlines become equal when the user selects both.
	fn select_outline(&mut self, scope: OutlineScope, cx: &mut Context<Self>) {
		if scope == OutlineScope::Both {
			let mut crosshair = self.state.crosshair;
			let outline = self.outline_scope().get(&crosshair);
			scope.set(&mut crosshair, outline);
			self.edit_crosshair(crosshair, true, cx);
		}
		self.outline_scope = scope;
		self.color_picker = None;
		cx.notify();
	}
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

/// The four bars, with one of them in full color.
fn side_picture(side: usize, color: Rgba) -> Div {
	let mut index = 0;
	div().relative().size(theme::ICON_SIZE).children(SIDE_PICTURE.map(
		|[left, top, width, height]| {
			let is_side = index == side;
			index += 1;
			div()
				.absolute()
				.left(rems(left))
				.top(rems(top))
				.w(rems(width))
				.h(rems(height))
				.bg(color)
				.when(!is_side, |bar| bar.opacity(OTHER_SIDE_OPACITY))
		},
	))
}
