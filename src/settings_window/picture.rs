use std::collections::HashMap;
use std::sync::Arc;

use deadeye::crosshair::{Crosshair, Offset};
use deadeye::profiles::Profile;
use deadeye::render::{CrosshairImage, render_crosshair, render_thumbnail};
use gpui::{Img, Pixels, RenderImage, Window, img, prelude::*, px};
use image::{Frame, ImageBuffer, Rgba};

const MAX_ZOOM: usize = 14;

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

/// The enlarged crosshair on the stage, which only a change renders again.
#[derive(Default)]
pub struct StagePicture(Option<(StageSource, Picture)>);

#[derive(Clone, Copy, PartialEq)]
struct StageSource {
	crosshair: Crosshair,
	crosshair_scale: f32,
	window_scale: f32,
	zoom: usize,
}

pub struct StageFrame {
	pub crosshair: Crosshair,
	pub crosshair_scale: f32,
	pub available: Pixels,
	/// Keeps a drag from changing the zoom back and forth.
	pub is_dragging: bool,
}

pub struct StageView {
	pub picture: Img,
	pub zoom: usize,
	pub visible_size: (usize, usize),
}

impl StagePicture {
	pub fn show(&mut self, frame: &StageFrame, window: &mut Window) -> StageView {
		// The stage does not show the position, so a move keeps the image.
		let crosshair = Crosshair { offset: Offset::default(), ..frame.crosshair };
		let window_scale = window.scale_factor();
		let image = render_crosshair(&crosshair, frame.crosshair_scale);
		let mut zoom =
			fitting_zoom(image.side_length, f32::from(frame.available) * window_scale);
		if frame.is_dragging
			&& let Some((shown, _)) = &self.0
		{
			zoom = zoom.min(shown.zoom);
		}
		let source = StageSource {
			crosshair,
			crosshair_scale: frame.crosshair_scale,
			window_scale,
			zoom,
		};
		if let Some((_, outdated)) = self.0.take_if(|(shown, _)| *shown != source) {
			outdated.free(window);
		}
		let (_, picture) = self.0.get_or_insert_with(|| {
			(source, Picture::new(&image.enlarged(zoom), window_scale))
		});
		StageView {
			picture: picture.element(),
			zoom,
			visible_size: image.visible_size(),
		}
	}
}

#[expect(
	clippy::cast_possible_truncation,
	clippy::cast_sign_loss,
	reason = "The quotient of two lengths is positive and small."
)]
fn fitting_zoom(side_length: usize, available: f32) -> usize {
	((available / side_length as f32) as usize).clamp(1, MAX_ZOOM)
}

/// The small crosshairs of the profile tiles.
#[derive(Default)]
pub struct Thumbnails(HashMap<String, (ThumbnailSource, Picture)>);

#[derive(Clone, Copy, PartialEq)]
struct ThumbnailSource {
	crosshair: Crosshair,
	window_scale: f32,
	max_side_length: usize,
}

impl Thumbnails {
	pub fn show(
		&mut self,
		profile: &Profile,
		max_size: Pixels,
		window: &mut Window,
	) -> Img {
		let window_scale = window.scale_factor();
		#[expect(
			clippy::cast_possible_truncation,
			clippy::cast_sign_loss,
			reason = "The size of a tile is positive and small."
		)]
		let max_side_length = (f32::from(max_size) * window_scale) as usize;
		let source = ThumbnailSource {
			crosshair: Crosshair { offset: Offset::default(), ..profile.crosshair },
			window_scale,
			max_side_length,
		};
		if self.0.get(&profile.name).is_none_or(|(shown, _)| *shown != source) {
			let image =
				render_thumbnail(&source.crosshair, max_side_length, window_scale);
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
