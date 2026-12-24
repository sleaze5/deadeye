use std::array;

use crate::crosshair::{Color, Crosshair, Outline, Shape};

const SAMPLES_PER_AXIS: usize = 4;
const SAMPLES_PER_PIXEL: usize = SAMPLES_PER_AXIS * SAMPLES_PER_AXIS;
/// No point of a pixel is farther from its center: half of the square root of 2.
const PIXEL_RADIUS: f32 = std::f32::consts::FRAC_1_SQRT_2;

type PremultipliedRgba = [f32; 4];

/// A square image whose center is the center of the crosshair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrosshairImage {
	pub side_length: usize,
	/// Rows from top to bottom in the format of Windows: premultiplied, with alpha in
	/// the highest byte, then red, green, and blue.
	pub pixels: Vec<u32>,
}

impl CrosshairImage {
	/// The width and the height without the transparent border.
	pub fn visible_size(&self) -> (usize, usize) {
		let is_visible = |column: usize, row: usize| {
			self.pixels[row * self.side_length + column] >> 24 != 0
		};
		let indices = 0..self.side_length;
		let span = |is_line_visible: &dyn Fn(usize) -> bool| {
			let first = indices.clone().find(|line| is_line_visible(*line));
			let last = indices.clone().rfind(|line| is_line_visible(*line));
			first.zip(last).map_or(0, |(first, last)| last - first + 1)
		};
		(
			span(&|column| indices.clone().any(|row| is_visible(column, row))),
			span(&|row| indices.clone().any(|column| is_visible(column, row))),
		)
	}

	/// Repeats each pixel, so that the enlarged image stays sharp.
	#[must_use]
	pub fn enlarged(&self, zoom: usize) -> Self {
		let side_length = self.side_length * zoom;
		let pixels = (0..side_length * side_length)
			.map(|index| {
				let (column, row) =
					(index % side_length / zoom, index / side_length / zoom);
				self.pixels[row * self.side_length + column]
			})
			.collect();
		Self { side_length, pixels }
	}

	/// Averages the pixels that each pixel of the smaller image covers.
	fn reduced(&self, side_length: usize) -> Self {
		let covered = |index: usize| {
			let start = index * self.side_length / side_length;
			let end = ((index + 1) * self.side_length).div_ceil(side_length);
			start..end
		};
		let pixels = (0..side_length * side_length)
			.map(|index| {
				let columns = covered(index % side_length);
				let mut sums = [0_usize; 4];
				let mut count = 0;
				for row in covered(index / side_length) {
					for column in columns.clone() {
						let pixel = self.pixels[row * self.side_length + column];
						for (sum, channel) in sums.iter_mut().zip(pixel.to_le_bytes()) {
							*sum += usize::from(channel);
						}
						count += 1;
					}
				}
				u32::from_le_bytes(
					sums.map(|sum| u8::try_from(sum / count).unwrap_or(u8::MAX)),
				)
			})
			.collect();
		Self { side_length, pixels }
	}
}

/// A picture of the crosshair for a list. It has the size of the crosshair on the
/// monitor, unless that is more than `max_side_length`.
pub fn render_thumbnail(
	crosshair: &Crosshair,
	max_side_length: usize,
	scale_factor: f32,
) -> CrosshairImage {
	let image = render_crosshair(crosshair, scale_factor);
	if image.side_length > max_side_length {
		image.reduced(max_side_length.max(1))
	} else {
		image
	}
}

#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss,
	reason = "The ranges of a crosshair keep the reach positive and small."
)]
pub fn render_crosshair(crosshair: &Crosshair, scale_factor: f32) -> CrosshairImage {
	let layers: Vec<Layer> =
		[bars_layer(crosshair, scale_factor), dot_layer(crosshair, scale_factor)]
			.into_iter()
			.flatten()
			.collect();
	let centered_stroke_px = if crosshair.bars.is_any_visible() {
		crosshair.bars.thickness_px
	} else {
		crosshair.dot.size_px
	};
	// A stroke with an odd width is sharp only around the middle of a pixel.
	let odd_stroke_pixel = scaled(centered_stroke_px, scale_factor) as usize % 2;
	let reach = layers.iter().map(Layer::reach).fold(0.0, f32::max).ceil() as usize;
	let side_length = 2 * (reach + 1) + odd_stroke_pixel;
	let center = side_length as f32 / 2.0;
	let pixels = (0..side_length * side_length)
		.map(|index| {
			let left = (index % side_length) as f32 - center;
			let top = (index / side_length) as f32 - center;
			render_pixel(&layers, left, top)
		})
		.collect();
	CrosshairImage { side_length, pixels }
}

fn bars_layer(crosshair: &Crosshair, scale_factor: f32) -> Option<Layer> {
	let bars = &crosshair.bars;
	if !bars.is_any_visible() {
		return None;
	}
	let half_length = scaled(bars.length_px, scale_factor) / 2.0;
	let half_thickness = scaled(bars.thickness_px, scale_factor) / 2.0;
	// The gap starts at the edge of the pixel in the center, so that the ends stay sharp.
	let center_edge = half_thickness.fract();
	let distance = center_edge + scaled(bars.gap_px, scale_factor) + half_length;
	let corner_radius = match bars.shape {
		Shape::Rounded => half_thickness.min(half_length),
		Shape::Sharp => 0.0,
	};
	let vertical_bar = |center_y| RoundedRectangle {
		center_x: 0.0,
		center_y,
		half_width: half_thickness,
		half_height: half_length,
		corner_radius,
	};
	let horizontal_bar = |center_x| RoundedRectangle {
		center_x,
		center_y: 0.0,
		half_width: half_length,
		half_height: half_thickness,
		corner_radius,
	};
	let shapes = [
		(bars.has_top, vertical_bar(-distance)),
		(bars.has_bottom, vertical_bar(distance)),
		(bars.has_left, horizontal_bar(-distance)),
		(bars.has_right, horizontal_bar(distance)),
	]
	.into_iter()
	.filter_map(|(is_shown, bar)| is_shown.then_some(bar))
	.collect();
	let fill = premultiply(bars.color, bars.opacity_percent);
	Some(Layer::new(shapes, fill, &bars.outline, scale_factor))
}

fn dot_layer(crosshair: &Crosshair, scale_factor: f32) -> Option<Layer> {
	let dot = &crosshair.dot;
	let half_size = scaled(dot.size_px, scale_factor) / 2.0;
	let shape = RoundedRectangle {
		center_x: 0.0,
		center_y: 0.0,
		half_width: half_size,
		half_height: half_size,
		corner_radius: match dot.shape {
			Shape::Rounded => half_size,
			Shape::Sharp => 0.0,
		},
	};
	let fill = premultiply(dot.color, dot.opacity_percent);
	dot.is_shown.then(|| Layer::new(vec![shape], fill, &dot.outline, scale_factor))
}

fn scaled(length_px: i32, scale_factor: f32) -> f32 {
	(length_px as f32 * scale_factor).round()
}

#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss,
	reason = "A channel is from 0 to 255."
)]
fn render_pixel(layers: &[Layer], left: f32, top: f32) -> u32 {
	let has_one_color =
		layers.iter().all(|layer| layer.has_one_color_around(left + 0.5, top + 0.5));
	let color = if has_one_color {
		color_at(layers, left + 0.5, top + 0.5)
	} else {
		average_color(layers, left, top)
	};
	let [red, green, blue, alpha] =
		color.map(|channel| (channel * 255.0).round() as u32);
	alpha << 24 | red << 16 | green << 8 | blue
}

fn average_color(layers: &[Layer], left: f32, top: f32) -> PremultipliedRgba {
	let mut sums = [0.0; 4];
	for index in 0..SAMPLES_PER_PIXEL {
		let position = |step: usize| (step as f32 + 0.5) / SAMPLES_PER_AXIS as f32;
		let x = left + position(index % SAMPLES_PER_AXIS);
		let y = top + position(index / SAMPLES_PER_AXIS);
		for (sum, channel) in sums.iter_mut().zip(color_at(layers, x, y)) {
			*sum += channel;
		}
	}
	sums.map(|sum| sum / SAMPLES_PER_PIXEL as f32)
}

fn color_at(layers: &[Layer], x: f32, y: f32) -> PremultipliedRgba {
	layers.iter().fold([0.0; 4], |below, layer| {
		let above = layer.color_at(x, y);
		let transparency = 1.0 - above[3];
		array::from_fn(|channel| above[channel] + below[channel] * transparency)
	})
}

fn premultiply(color: Color, opacity_percent: i32) -> PremultipliedRgba {
	let opacity = opacity_percent as f32 / 100.0;
	let channel = |value: u8| f32::from(value) / 255.0 * opacity;
	[channel(color.red), channel(color.green), channel(color.blue), opacity]
}

struct Layer {
	shapes: Vec<RoundedRectangle>,
	fill: PremultipliedRgba,
	outline: PremultipliedRgba,
	/// Zero without an outline.
	outline_thickness: f32,
}

impl Layer {
	fn new(
		shapes: Vec<RoundedRectangle>,
		fill: PremultipliedRgba,
		outline: &Outline,
		scale_factor: f32,
	) -> Self {
		Self {
			shapes,
			fill,
			outline: premultiply(outline.color, outline.opacity_percent),
			outline_thickness: if outline.is_shown {
				scaled(outline.thickness_px, scale_factor)
			} else {
				0.0
			},
		}
	}

	fn color_at(&self, x: f32, y: f32) -> PremultipliedRgba {
		let distance = self.distance_to_nearest_shape(x, y);
		if distance <= 0.0 {
			self.fill
		} else if distance <= self.outline_thickness {
			self.outline
		} else {
			[0.0; 4]
		}
	}

	/// A distance changes at most as much as the position, so an edge that is farther
	/// than the radius of a pixel never crosses it.
	fn has_one_color_around(&self, center_x: f32, center_y: f32) -> bool {
		let distance = self.distance_to_nearest_shape(center_x, center_y);
		distance.abs() > PIXEL_RADIUS
			&& (distance - self.outline_thickness).abs() > PIXEL_RADIUS
	}

	fn distance_to_nearest_shape(&self, x: f32, y: f32) -> f32 {
		self.shapes
			.iter()
			.map(|shape| shape.signed_distance(x, y))
			.fold(f32::INFINITY, f32::min)
	}

	fn reach(&self) -> f32 {
		let farthest_edge = self
			.shapes
			.iter()
			.map(|shape| {
				let horizontal = shape.center_x.abs() + shape.half_width;
				let vertical = shape.center_y.abs() + shape.half_height;
				horizontal.max(vertical)
			})
			.fold(0.0, f32::max);
		farthest_edge + self.outline_thickness
	}
}

pub(crate) struct RoundedRectangle {
	pub(crate) center_x: f32,
	pub(crate) center_y: f32,
	pub(crate) half_width: f32,
	pub(crate) half_height: f32,
	pub(crate) corner_radius: f32,
}

impl RoundedRectangle {
	/// Negative inside the shape.
	pub(crate) fn signed_distance(&self, x: f32, y: f32) -> f32 {
		let outside_x =
			(x - self.center_x).abs() - (self.half_width - self.corner_radius);
		let outside_y =
			(y - self.center_y).abs() - (self.half_height - self.corner_radius);
		// A sharp shape keeps the corners of its outline sharp.
		if self.corner_radius == 0.0 {
			return outside_x.max(outside_y);
		}
		outside_x.max(0.0).hypot(outside_y.max(0.0)) + outside_x.max(outside_y).min(0.0)
			- self.corner_radius
	}
}
