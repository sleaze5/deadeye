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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NumberField {
	Length,
	Thickness,
	Gap,
	Size,
	Opacity(Part),
	OutlineThickness(Part),
	OutlineOpacity(Part),
	HorizontalOffset,
	VerticalOffset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ColorField {
	Fill(Part),
	Outline(Part),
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

	pub fn outline(self, crosshair: &mut Crosshair) -> &mut Outline {
		match self {
			Self::Bars => &mut crosshair.bars.outline,
			Self::Dot => &mut crosshair.dot.outline,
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
			Self::HorizontalOffset => "Horizontal",
			Self::VerticalOffset => "Vertical",
		}
	}

	/// Names the setting without its card, for screen readers.
	pub fn full_label(self) -> &'static str {
		match self {
			Self::Length => "Length of the bars",
			Self::Thickness => "Thickness of the bars",
			Self::Gap => "Gap of the bars",
			Self::Size => "Size of the dot",
			Self::Opacity(Part::Bars) => "Opacity of the bars",
			Self::Opacity(Part::Dot) => "Opacity of the dot",
			Self::OutlineThickness(Part::Bars) => {
				"Thickness of the outline of the bars"
			},
			Self::OutlineThickness(Part::Dot) => "Thickness of the outline of the dot",
			Self::OutlineOpacity(Part::Bars) => "Opacity of the outline of the bars",
			Self::OutlineOpacity(Part::Dot) => "Opacity of the outline of the dot",
			Self::HorizontalOffset => "Horizontal position",
			Self::VerticalOffset => "Vertical position",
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
		// The copy lets both directions share one path to the value.
		let mut crosshair = *crosshair;
		*self.slot(&mut crosshair)
	}

	pub fn set(self, crosshair: &mut Crosshair, value: i32) {
		let range = self.range();
		*self.slot(crosshair) = value.clamp(*range.start(), *range.end());
	}

	fn slot(self, crosshair: &mut Crosshair) -> &mut i32 {
		match self {
			Self::Length => &mut crosshair.bars.length_px,
			Self::Thickness => &mut crosshair.bars.thickness_px,
			Self::Gap => &mut crosshair.bars.gap_px,
			Self::Size => &mut crosshair.dot.size_px,
			Self::Opacity(Part::Bars) => &mut crosshair.bars.opacity_percent,
			Self::Opacity(Part::Dot) => &mut crosshair.dot.opacity_percent,
			Self::OutlineThickness(part) => &mut part.outline(crosshair).thickness_px,
			Self::OutlineOpacity(part) => &mut part.outline(crosshair).opacity_percent,
			Self::HorizontalOffset => &mut crosshair.offset.x_px,
			Self::VerticalOffset => &mut crosshair.offset.y_px,
		}
	}
}

impl ColorField {
	pub fn label(self) -> &'static str {
		match self {
			Self::Fill(Part::Bars) => "Color of the bars",
			Self::Fill(Part::Dot) => "Color of the dot",
			Self::Outline(Part::Bars) => "Color of the outline of the bars",
			Self::Outline(Part::Dot) => "Color of the outline of the dot",
		}
	}

	pub fn get(self, crosshair: &Crosshair) -> Color {
		let mut crosshair = *crosshair;
		*self.slot(&mut crosshair)
	}

	pub fn set(self, crosshair: &mut Crosshair, color: Color) {
		*self.slot(crosshair) = color;
	}

	fn slot(self, crosshair: &mut Crosshair) -> &mut Color {
		match self {
			Self::Fill(Part::Bars) => &mut crosshair.bars.color,
			Self::Fill(Part::Dot) => &mut crosshair.dot.color,
			Self::Outline(part) => &mut part.outline(crosshair).color,
		}
	}
}
