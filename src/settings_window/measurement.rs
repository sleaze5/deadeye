use deadeye::crosshair::Crosshair;
use deadeye::render::{BarEdges, bar_edges, scaled};
use gpui::{Point, point};

use super::fields::{NumberField, OutlineScope};

/// The space between the crosshair and the line, in pixels of the monitor.
const DISTANCE: f32 = 1.5;

/// A line that shows the length of a number on the crosshair. Its ends are distances
/// from the center, in pixels of the monitor.
#[derive(Clone, Debug, PartialEq)]
pub struct Measurement {
	pub start: Point<f32>,
	pub end: Point<f32>,
	pub text: String,
}

/// The direction of the bar that carries the line.
#[derive(Clone, Copy)]
enum Side {
	Top,
	Bottom,
	Left,
	Right,
}

impl Side {
	/// `along` grows from the center to the end of the bar, and `across` to the free side
	/// of it.
	fn place(self, along: f32, across: f32) -> Point<f32> {
		match self {
			Self::Top => point(across, -along),
			Self::Bottom => point(across, along),
			Self::Left => point(-along, across),
			Self::Right => point(along, across),
		}
	}
}

/// `None` for a number that has no length on the crosshair, such as the opacity.
pub fn measure(
	field: NumberField,
	crosshair: &Crosshair,
	scale_factor: f32,
) -> Option<Measurement> {
	let (bars, dot) = (&crosshair.bars, &crosshair.dot);
	let BarEdges { center, inner, outer, half_thickness } =
		bar_edges(bars, scale_factor);
	let half_size = scaled(dot.size_px, scale_factor) / 2.0;
	let outline_width = |outline: deadeye::crosshair::Outline| {
		if outline.is_shown { scaled(outline.thickness_px, scale_factor) } else { 0.0 }
	};
	let (bar_outline, dot_outline) =
		(outline_width(bars.outline), outline_width(dot.outline));
	let below_bar = half_thickness + bar_outline + DISTANCE;
	let below_dot = half_size + dot_outline + DISTANCE;
	let is_dot_outline = field == NumberField::OutlineThickness(OutlineScope::Dot)
		|| !bars.is_any_visible();
	let bar_side = [
		(bars.has_right, Side::Right),
		(bars.has_left, Side::Left),
		(bars.has_bottom, Side::Bottom),
		(bars.has_top, Side::Top),
	]
	.into_iter()
	.find_map(|(is_shown, side)| (is_shown && bars.is_shown).then_some(side));
	let (side, start, end) = match field {
		NumberField::Gap => (bar_side?, (center, below_bar), (inner, below_bar)),
		NumberField::Length => (bar_side?, (inner, below_bar), (outer, below_bar)),
		NumberField::Thickness => {
			let beyond = outer + bar_outline + DISTANCE;
			(bar_side?, (beyond, -half_thickness), (beyond, half_thickness))
		},
		NumberField::Size => {
			(Side::Right, (-half_size, below_dot), (half_size, below_dot))
		},
		NumberField::OutlineThickness(_) if is_dot_outline => {
			if !dot.is_shown {
				return None;
			}
			let end = half_size + dot_outline;
			(Side::Right, (half_size, below_dot), (end, below_dot))
		},
		NumberField::OutlineThickness(_) => {
			(bar_side?, (outer, below_bar), (outer + bar_outline, below_bar))
		},
		NumberField::Opacity(_)
		| NumberField::OutlineOpacity(_)
		| NumberField::HorizontalOffset
		| NumberField::VerticalOffset => return None,
	};
	Some(Measurement {
		start: side.place(start.0, start.1),
		end: side.place(end.0, end.1),
		text: format!("{}{}", field.get(crosshair), field.unit()),
	})
}
