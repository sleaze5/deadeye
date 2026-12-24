use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use deadeye::crosshair::{Color, Crosshair, Offset};
use deadeye::profiles::Profile;
use deadeye::render::{CrosshairImage, render_crosshair, render_silhouette};
use gpui::{Img, Pixels, RenderImage, Window, img, prelude::*, px};
use image::{Frame, ImageBuffer, Rgba};

use super::theme;

/// Steps that leave some space around the crosshair, so that a small change of its size
/// rarely changes the zoom.
const ZOOMS: [usize; 10] = [1, 2, 3, 4, 6, 8, 12, 16, 20, 24];

/// An image that covers whole pixels of the monitor, so that it stays sharp.
struct Picture {
	image: Arc<RenderImage>,
	side_length: Pixels,
}

impl Picture {
	fn new(image: &CrosshairImage, window_scale: f32) -> Self {
		let bytes: Vec<u8> =
			image.pixels.iter().copied().flat_map(to_straight_bgra).collect();
		let side = u32::try_from(image.side_length).unwrap_or_default();
		let buffer: ImageBuffer<Rgba<u8>, Vec<u8>> =
			ImageBuffer::from_raw(side, side, bytes).unwrap_or_default();
		Self {
			image: Arc::new(RenderImage::new([Frame::new(buffer)])),
			side_length: px(image.side_length as f32 / window_scale),
		}
	}

	fn element(&self) -> Img {
		img(Arc::clone(&self.image)).flex_none().size(self.side_length)
	}

	fn free(self, window: &mut Window) {
		// If the atlas keeps the image, only its memory is lost.
		let _ = window.drop_image(self.image);
	}
}

/// The enlarged crosshair in the viewport, which only a change renders again.
#[derive(Default)]
pub struct Preview(Option<(PreviewSource, Picture, PreviewSize)>);

#[derive(Clone, Copy, PartialEq)]
struct PreviewSource {
	crosshair: Crosshair,
	crosshair_scale: f32,
	window_scale: f32,
	zoom: usize,
}

#[derive(Clone, Copy)]
pub struct PreviewFrame {
	pub crosshair: Crosshair,
	pub crosshair_scale: f32,
	pub available: Pixels,
	/// Keeps a drag from changing the zoom back and forth.
	pub is_dragging: bool,
}

/// The size of the crosshair in pixels of the monitor.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct PreviewSize {
	pub zoom: usize,
	pub side_length: usize,
	pub visible_columns: Range<usize>,
	pub visible_rows: Range<usize>,
}

pub struct PreviewImage {
	pub image: Arc<RenderImage>,
	pub side_length: Pixels,
	pub size: PreviewSize,
}

impl Preview {
	pub fn show(&mut self, frame: &PreviewFrame, window: &mut Window) -> PreviewImage {
		// The viewport does not show the position, so a move keeps the image.
		let crosshair = Crosshair { offset: Offset::default(), ..frame.crosshair };
		let window_scale = window.scale_factor();
		let image = render_crosshair(&crosshair, frame.crosshair_scale);
		let mut zoom =
			fitting_zoom(image.side_length, f32::from(frame.available) * window_scale);
		if frame.is_dragging
			&& let Some((shown, ..)) = &self.0
		{
			zoom = zoom.min(shown.zoom);
		}
		let source = PreviewSource {
			crosshair,
			crosshair_scale: frame.crosshair_scale,
			window_scale,
			zoom,
		};
		if let Some((_, outdated, _)) = self.0.take_if(|(shown, ..)| *shown != source) {
			outdated.free(window);
		}
		let (_, picture, size) = self.0.get_or_insert_with(|| {
			let (visible_columns, visible_rows) = image.visible_area();
			let side_length = image.side_length;
			let size = PreviewSize { zoom, side_length, visible_columns, visible_rows };
			(source, Picture::new(&image.enlarged(zoom), window_scale), size)
		});
		PreviewImage {
			image: Arc::clone(&picture.image),
			side_length: picture.side_length,
			size: size.clone(),
		}
	}

	/// The size in the last frame.
	pub fn size(&self) -> PreviewSize {
		self.0.as_ref().map_or_default(|(_, _, size)| size.clone())
	}
}

fn fitting_zoom(side_length: usize, available: f32) -> usize {
	let fits = |zoom: &&usize| (side_length * **zoom) as f32 <= available;
	ZOOMS.iter().rfind(fits).copied().unwrap_or(ZOOMS[0])
}

/// The small crosshairs of the profile list.
#[derive(Default)]
pub struct Silhouettes(HashMap<String, (SilhouetteSource, Picture)>);

#[derive(Clone, Copy, PartialEq)]
struct SilhouetteSource {
	crosshair: Crosshair,
	color: Color,
	window_scale: f32,
	max_side_length: usize,
}

impl Silhouettes {
	pub fn show(
		&mut self,
		profile: &Profile,
		color: Color,
		max_size: Pixels,
		window: &mut Window,
	) -> Img {
		let window_scale = window.scale_factor();
		#[expect(
			clippy::cast_possible_truncation,
			clippy::cast_sign_loss,
			reason = "The size of a row is positive and small."
		)]
		let max_side_length = (f32::from(max_size) * window_scale) as usize;
		let source = SilhouetteSource {
			crosshair: Crosshair { offset: Offset::default(), ..profile.crosshair },
			color,
			window_scale,
			max_side_length,
		};
		if self.0.get(&profile.name).is_none_or(|(shown, _)| *shown != source) {
			let text_scale = window.rem_size() / px(theme::BASE_TEXT_SIZE);
			let image = render_silhouette(
				&source.crosshair,
				color,
				max_side_length,
				window_scale * text_scale,
			);
			let shown = (source, Picture::new(&image, window_scale));
			if let Some((_, outdated)) = self.0.insert(profile.name.clone(), shown) {
				outdated.free(window);
			}
		}
		self.0[&profile.name].1.element()
	}

	/// Frees the pictures of profiles that are gone.
	pub fn keep(&mut self, profiles: &[Profile], window: &mut Window) {
		let is_gone = |name: &str| !profiles.iter().any(|profile| profile.name == name);
		for (_, (_, picture)) in self.0.extract_if(|name, _| is_gone(name)) {
			picture.free(window);
		}
	}
}

/// GPUI takes the bytes as blue, green, red, and an alpha that is not premultiplied.
fn to_straight_bgra(pixel: u32) -> [u8; 4] {
	let [blue, green, red, alpha] = pixel.to_le_bytes();
	let straight = |channel: u8| {
		(u32::from(channel) * 255).checked_div(u32::from(alpha)).unwrap_or(0).min(255)
			as u8
	};
	[straight(blue), straight(green), straight(red), alpha]
}
