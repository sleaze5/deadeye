use crate::crosshair::Color;
use crate::render::{CrosshairImage, RoundedRectangle};

/// Draws smooth shapes into the pixels of a window without a graphics library. The
/// pixels have the format of a [`CrosshairImage`].
pub struct Canvas<'a> {
	pixels: &'a mut [u32],
	width: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Area {
	pub left: f32,
	pub top: f32,
	pub width: f32,
	pub height: f32,
}

impl Area {
	#[must_use]
	pub fn inset(self, distance: f32) -> Self {
		Self {
			left: self.left + distance,
			top: self.top + distance,
			width: self.width - 2.0 * distance,
			height: self.height - 2.0 * distance,
		}
	}

	fn rounded(self, corner_radius: f32) -> RoundedRectangle {
		let (half_width, half_height) = (self.width / 2.0, self.height / 2.0);
		RoundedRectangle {
			center_x: self.left + half_width,
			center_y: self.top + half_height,
			half_width,
			half_height,
			corner_radius: corner_radius.min(half_width).min(half_height),
		}
	}
}

impl<'a> Canvas<'a> {
	pub fn new(pixels: &'a mut [u32], width: usize) -> Self {
		Self { pixels, width }
	}

	pub fn fill(&mut self, area: Area, corner_radius: f32, color: Color) {
		let shape = area.rounded(corner_radius);
		let opaque = u32::from_le_bytes([color.blue, color.green, color.red, u8::MAX]);
		#[expect(
			clippy::cast_possible_truncation,
			clippy::cast_sign_loss,
			reason = "The cast keeps the area inside the picture."
		)]
		let rows = area.top.floor() as usize..(area.top + area.height).ceil() as usize;
		#[expect(
			clippy::cast_possible_truncation,
			clippy::cast_sign_loss,
			reason = "The cast keeps the area inside the picture."
		)]
		let columns = area.left.floor() as usize
			..((area.left + area.width).ceil() as usize).min(self.width);
		for row in rows {
			for column in columns.clone() {
				if let Some(pixel) = self.pixels.get_mut(row * self.width + column) {
					let source = faded(opaque, coverage(&shape, column, row));
					*pixel = over(source, *pixel);
				}
			}
		}
	}

	/// Draws the image around a pixel.
	pub fn draw_image(
		&mut self,
		image: &CrosshairImage,
		center_column: usize,
		center_row: usize,
	) {
		let half = image.side_length / 2;
		for (index, source) in image.pixels.iter().enumerate() {
			let column = (center_column + index % image.side_length).checked_sub(half);
			let row = (center_row + index / image.side_length).checked_sub(half);
			let (Some(column), Some(row)) = (column, row) else {
				continue;
			};
			if column < self.width
				&& let Some(pixel) = self.pixels.get_mut(row * self.width + column)
			{
				*pixel = over(*source, *pixel);
			}
		}
	}

	/// Makes the pixels opaque inside the area and clear outside. Text of GDI leaves
	/// pixels without alpha, so this comes last.
	pub fn cut_out(&mut self, area: Area, corner_radius: f32) {
		const OPAQUE: u32 = 0xFF00_0000;
		let shape = area.rounded(corner_radius);
		for (index, pixel) in self.pixels.iter_mut().enumerate() {
			let coverage = coverage(&shape, index % self.width, index / self.width);
			*pixel = faded(*pixel | OPAQUE, coverage);
		}
	}
}

/// How much of the pixel the shape covers, from 0 to 1.
fn coverage(shape: &RoundedRectangle, column: usize, row: usize) -> f32 {
	let distance = shape.signed_distance(column as f32 + 0.5, row as f32 + 0.5);
	(0.5 - distance).clamp(0.0, 1.0)
}

#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss,
	reason = "The share of a channel is from 0 to 255."
)]
fn faded(pixel: u32, share: f32) -> u32 {
	let fade = |channel: u8| (f32::from(channel) * share).round() as u8;
	u32::from_le_bytes(pixel.to_le_bytes().map(fade))
}

/// Both pixels have premultiplied colors.
fn over(source: u32, below: u32) -> u32 {
	let source = source.to_le_bytes();
	let below = below.to_le_bytes();
	let transparency = u32::from(u8::MAX - source[3]);
	u32::from_le_bytes(std::array::from_fn(|index| {
		let hidden = u32::from(below[index]) * transparency;
		let rest = (hidden + u32::from(u8::MAX) / 2) / u32::from(u8::MAX);
		source[index].saturating_add(u8::try_from(rest).unwrap_or(u8::MAX))
	}))
}
