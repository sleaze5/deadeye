use std::fmt;
use std::ops::RangeInclusive;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

pub const BAR_LENGTH_RANGE: RangeInclusive<i32> = 1..=50;
pub const BAR_THICKNESS_RANGE: RangeInclusive<i32> = 1..=20;
pub const BAR_GAP_RANGE: RangeInclusive<i32> = 0..=50;
pub const DOT_SIZE_RANGE: RangeInclusive<i32> = 1..=30;
pub const OUTLINE_THICKNESS_RANGE: RangeInclusive<i32> = 1..=10;
pub const OPACITY_RANGE: RangeInclusive<i32> = 0..=100;
pub const OFFSET_RANGE: RangeInclusive<i32> = -500..=500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Crosshair {
	pub bars: Bars,
	pub dot: Dot,
	pub offset: Offset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[expect(
	clippy::struct_excessive_bools,
	reason = "The user shows each bar apart from the others."
)]
pub struct Bars {
	pub is_shown: bool,
	pub has_top: bool,
	pub has_bottom: bool,
	pub has_left: bool,
	pub has_right: bool,
	/// Turns the bars by 45° to the right, so that the top bar points to the top right
	/// corner of the monitor.
	pub is_angled: bool,
	pub color: Color,
	pub length_px: i32,
	pub thickness_px: i32,
	pub gap_px: i32,
	pub shape: Shape,
	pub opacity_percent: i32,
	pub outline: Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dot {
	pub is_shown: bool,
	pub color: Color,
	pub size_px: i32,
	pub shape: Shape,
	pub opacity_percent: i32,
	pub outline: Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outline {
	pub is_shown: bool,
	pub color: Color,
	pub thickness_px: i32,
	pub opacity_percent: i32,
}

/// The distance from the center of the monitor, in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offset {
	pub x_px: i32,
	pub y_px: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
	Rounded,
	Sharp,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Color {
	pub red: u8,
	pub green: u8,
	pub blue: u8,
}

impl Color {
	pub const BLACK: Self = Self::new(0x00, 0x00, 0x00);
	pub const WHITE: Self = Self::new(0xFF, 0xFF, 0xFF);

	pub const fn new(red: u8, green: u8, blue: u8) -> Self {
		Self { red, green, blue }
	}
}

impl Default for Bars {
	fn default() -> Self {
		Self {
			is_shown: true,
			has_top: true,
			has_bottom: true,
			has_left: true,
			has_right: true,
			is_angled: false,
			color: Color::WHITE,
			length_px: 6,
			thickness_px: 1,
			gap_px: 12,
			shape: Shape::Rounded,
			opacity_percent: 100,
			outline: Outline::default(),
		}
	}
}

impl Default for Dot {
	fn default() -> Self {
		Self {
			is_shown: true,
			color: Color::WHITE,
			size_px: 2,
			shape: Shape::Rounded,
			opacity_percent: 100,
			outline: Outline::default(),
		}
	}
}

impl Default for Outline {
	fn default() -> Self {
		Self {
			is_shown: true,
			color: Color::BLACK,
			thickness_px: 1,
			opacity_percent: 100,
		}
	}
}

impl Crosshair {
	#[must_use]
	pub fn clamped(self) -> Self {
		let Self { bars, dot, offset } = self;
		Self {
			bars: Bars {
				length_px: clamp(bars.length_px, &BAR_LENGTH_RANGE),
				thickness_px: clamp(bars.thickness_px, &BAR_THICKNESS_RANGE),
				gap_px: clamp(bars.gap_px, &BAR_GAP_RANGE),
				opacity_percent: clamp(bars.opacity_percent, &OPACITY_RANGE),
				outline: bars.outline.clamped(),
				..bars
			},
			dot: Dot {
				size_px: clamp(dot.size_px, &DOT_SIZE_RANGE),
				opacity_percent: clamp(dot.opacity_percent, &OPACITY_RANGE),
				outline: dot.outline.clamped(),
				..dot
			},
			offset: Offset {
				x_px: clamp(offset.x_px, &OFFSET_RANGE),
				y_px: clamp(offset.y_px, &OFFSET_RANGE),
			},
		}
	}
}

impl Bars {
	pub fn is_any_visible(&self) -> bool {
		self.is_shown
			&& (self.has_top || self.has_bottom || self.has_left || self.has_right)
	}
}

impl Outline {
	fn clamped(self) -> Self {
		Self {
			thickness_px: clamp(self.thickness_px, &OUTLINE_THICKNESS_RANGE),
			opacity_percent: clamp(self.opacity_percent, &OPACITY_RANGE),
			..self
		}
	}
}

fn clamp(value: i32, range: &RangeInclusive<i32>) -> i32 {
	value.clamp(*range.start(), *range.end())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidColor;

impl fmt::Display for InvalidColor {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		formatter.write_str("Use a color such as #00FF7F.")
	}
}

impl std::error::Error for InvalidColor {}

impl FromStr for Color {
	type Err = InvalidColor;

	fn from_str(text: &str) -> Result<Self, InvalidColor> {
		let digits = text.trim();
		let digits = digits.strip_prefix('#').unwrap_or(digits);
		let is_valid = digits.len() == "RRGGBB".len()
			&& digits.bytes().all(|digit| digit.is_ascii_hexdigit());
		if !is_valid {
			return Err(InvalidColor);
		}
		let channel = |start: usize| {
			u8::from_str_radix(&digits[start..start + 2], 16).map_err(|_| InvalidColor)
		};
		Ok(Self::new(channel(0)?, channel(2)?, channel(4)?))
	}
}

impl fmt::Display for Color {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(formatter, "#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
	}
}

impl TryFrom<String> for Color {
	type Error = InvalidColor;

	fn try_from(text: String) -> Result<Self, InvalidColor> {
		text.parse()
	}
}

impl From<Color> for String {
	fn from(color: Color) -> Self {
		color.to_string()
	}
}
