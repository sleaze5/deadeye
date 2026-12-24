use std::ops::RangeInclusive;

use deadeye::crosshair::{
	BAR_GAP_RANGE, BAR_LENGTH_RANGE, BAR_THICKNESS_RANGE, Color, Crosshair,
	DOT_SIZE_RANGE, OFFSET_RANGE, OPACITY_RANGE, OUTLINE_THICKNESS_RANGE, Outline,
	Shape,
};

/// One of the two parts of a crosshair, which have settings of the same kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
	Bars,
	Dot,
}

/// The outlines that one property changes together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OutlineScope {
	Both,
	Bars,
	Dot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberField {
	Length,
	Thickness,
	Gap,
	Size,
	Opacity(Part),
	OutlineThickness(OutlineScope),
	OutlineOpacity(OutlineScope),
	HorizontalOffset,
	VerticalOffset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorField {
	Fill(Part),
	Outline(OutlineScope),
}

impl Part {
	pub fn is_shown(self, crosshair: &Crosshair) -> bool {
		match self {
			Self::Bars => crosshair.bars.is_shown,
			Self::Dot => crosshair.dot.is_shown,
		}
	}

	pub fn show(self, crosshair: &mut Crosshair, is_shown: bool) {
		match self {
			Self::Bars => crosshair.bars.is_shown = is_shown,
			Self::Dot => crosshair.dot.is_shown = is_shown,
		}
	}

	pub fn shape(self, crosshair: &Crosshair) -> Shape {
		match self {
			Self::Bars => crosshair.bars.shape,
			Self::Dot => crosshair.dot.shape,
		}
	}

	pub fn set_shape(self, crosshair: &mut Crosshair, shape: Shape) {
		match self {
			Self::Bars => crosshair.bars.shape = shape,
			Self::Dot => crosshair.dot.shape = shape,
		}
	}
}

impl OutlineScope {
	/// The outline of the bars stands for both.
	pub fn get(self, crosshair: &Crosshair) -> Outline {
		match self {
			Self::Both | Self::Bars => crosshair.bars.outline,
			Self::Dot => crosshair.dot.outline,
		}
	}

	pub fn set(self, crosshair: &mut Crosshair, outline: Outline) {
		if self != Self::Dot {
			crosshair.bars.outline = outline;
		}
		if self != Self::Bars {
			crosshair.dot.outline = outline;
		}
	}
}

impl NumberField {
	pub fn label(self) -> &'static str {
		match self {
			Self::Length => "Length",
			Self::Thickness | Self::OutlineThickness(_) => "Thickness",
			Self::Gap => "Gap",
			Self::Size => "Size",
			Self::Opacity(_) | Self::OutlineOpacity(_) => "Opacity",
			Self::HorizontalOffset => "X",
			Self::VerticalOffset => "Y",
		}
	}

	/// Names the property without its section, for screen readers.
	pub fn full_label(self) -> &'static str {
		match self {
			Self::Length => "Length of the bars",
			Self::Thickness => "Thickness of the bars",
			Self::Gap => "Gap of the bars",
			Self::Size => "Size of the dot",
			Self::Opacity(Part::Bars) => "Opacity of the bars",
			Self::Opacity(Part::Dot) => "Opacity of the dot",
			Self::OutlineThickness(OutlineScope::Both) => "Thickness of the outlines",
			Self::OutlineThickness(OutlineScope::Bars) => {
				"Thickness of the outline of the bars"
			},
			Self::OutlineThickness(OutlineScope::Dot) => {
				"Thickness of the outline of the dot"
			},
			Self::OutlineOpacity(OutlineScope::Both) => "Opacity of the outlines",
			Self::OutlineOpacity(OutlineScope::Bars) => {
				"Opacity of the outline of the bars"
			},
			Self::OutlineOpacity(OutlineScope::Dot) => {
				"Opacity of the outline of the dot"
			},
			Self::HorizontalOffset => "Horizontal offset",
			Self::VerticalOffset => "Vertical offset",
		}
	}

	pub fn range(self) -> RangeInclusive<i32> {
		match self {
			Self::Length => BAR_LENGTH_RANGE,
			Self::Thickness => BAR_THICKNESS_RANGE,
			Self::Gap => BAR_GAP_RANGE,
			Self::Size => DOT_SIZE_RANGE,
			Self::Opacity(_) | Self::OutlineOpacity(_) => OPACITY_RANGE,
			Self::OutlineThickness(_) => OUTLINE_THICKNESS_RANGE,
			Self::HorizontalOffset | Self::VerticalOffset => OFFSET_RANGE,
		}
	}

	pub fn unit(self) -> &'static str {
		match self {
			Self::Opacity(_) | Self::OutlineOpacity(_) => "%",
			_ => " px",
		}
	}

	pub fn get(self, crosshair: &Crosshair) -> i32 {
		match self {
			Self::Length => crosshair.bars.length_px,
			Self::Thickness => crosshair.bars.thickness_px,
			Self::Gap => crosshair.bars.gap_px,
			Self::Size => crosshair.dot.size_px,
			Self::Opacity(Part::Bars) => crosshair.bars.opacity_percent,
			Self::Opacity(Part::Dot) => crosshair.dot.opacity_percent,
			Self::OutlineThickness(scope) => scope.get(crosshair).thickness_px,
			Self::OutlineOpacity(scope) => scope.get(crosshair).opacity_percent,
			Self::HorizontalOffset => crosshair.offset.x_px,
			Self::VerticalOffset => crosshair.offset.y_px,
		}
	}

	pub fn set(self, crosshair: &mut Crosshair, value: i32) {
		let range = self.range();
		let value = value.clamp(*range.start(), *range.end());
		match self {
			Self::Length => crosshair.bars.length_px = value,
			Self::Thickness => crosshair.bars.thickness_px = value,
			Self::Gap => crosshair.bars.gap_px = value,
			Self::Size => crosshair.dot.size_px = value,
			Self::Opacity(Part::Bars) => crosshair.bars.opacity_percent = value,
			Self::Opacity(Part::Dot) => crosshair.dot.opacity_percent = value,
			Self::OutlineThickness(scope) => {
				let outline = scope.get(crosshair);
				scope.set(crosshair, Outline { thickness_px: value, ..outline });
			},
			Self::OutlineOpacity(scope) => {
				let outline = scope.get(crosshair);
				scope.set(crosshair, Outline { opacity_percent: value, ..outline });
			},
			Self::HorizontalOffset => crosshair.offset.x_px = value,
			Self::VerticalOffset => crosshair.offset.y_px = value,
		}
	}
}

impl ColorField {
	pub fn label(self) -> &'static str {
		match self {
			Self::Fill(Part::Bars) => "Color of the bars",
			Self::Fill(Part::Dot) => "Color of the dot",
			Self::Outline(OutlineScope::Both) => "Color of the outlines",
			Self::Outline(OutlineScope::Bars) => "Color of the outline of the bars",
			Self::Outline(OutlineScope::Dot) => "Color of the outline of the dot",
		}
	}

	pub fn get(self, crosshair: &Crosshair) -> Color {
		match self {
			Self::Fill(Part::Bars) => crosshair.bars.color,
			Self::Fill(Part::Dot) => crosshair.dot.color,
			Self::Outline(scope) => scope.get(crosshair).color,
		}
	}

	pub fn set(self, crosshair: &mut Crosshair, color: Color) {
		match self {
			Self::Fill(Part::Bars) => crosshair.bars.color = color,
			Self::Fill(Part::Dot) => crosshair.dot.color = color,
			Self::Outline(scope) => {
				let outline = scope.get(crosshair);
				scope.set(crosshair, Outline { color, ..outline });
			},
		}
	}
}
