use deadeye::crosshair::{Bars, Color, Crosshair, Dot, Outline, Shape};
use deadeye::render::{CrosshairImage, render_crosshair, render_thumbnail};

const WHITE_PIXEL: u32 = 0xFFFF_FFFF;
const BLACK_PIXEL: u32 = 0xFF00_0000;

fn without_outline() -> Outline {
	Outline { is_shown: false, ..Outline::default() }
}

fn only_dot(dot: Dot) -> Crosshair {
	Crosshair {
		bars: Bars { is_shown: false, ..Bars::default() },
		dot,
		..Crosshair::default()
	}
}

fn only_bars(bars: Bars) -> Crosshair {
	Crosshair {
		bars,
		dot: Dot { is_shown: false, ..Dot::default() },
		..Crosshair::default()
	}
}

fn count(image: &CrosshairImage, pixel: u32) -> usize {
	image.pixels.iter().filter(|candidate| **candidate == pixel).count()
}

#[test]
fn a_sharp_dot_fills_exactly_its_size() {
	let dot = Dot {
		size_px: 4,
		shape: Shape::Sharp,
		outline: without_outline(),
		..Dot::default()
	};
	let image = render_crosshair(&only_dot(dot), 1.0);
	assert_eq!(count(&image, WHITE_PIXEL), 16);
	assert_eq!(count(&image, 0), image.pixels.len() - 16);
	assert_eq!(image.visible_size(), (4, 4));
}

#[test]
fn a_sharp_outline_surrounds_the_dot() {
	let dot = Dot { size_px: 4, shape: Shape::Sharp, ..Dot::default() };
	let image = render_crosshair(&only_dot(dot), 1.0);
	assert_eq!(count(&image, WHITE_PIXEL), 16);
	assert_eq!(count(&image, BLACK_PIXEL), 6 * 6 - 4 * 4);
}

#[test]
fn an_odd_thickness_stays_sharp() {
	let bars = Bars {
		thickness_px: 1,
		length_px: 6,
		shape: Shape::Sharp,
		outline: without_outline(),
		..Bars::default()
	};
	let image = render_crosshair(&only_bars(bars), 1.0);
	assert_eq!(count(&image, WHITE_PIXEL), 4 * 6);
	assert_eq!(count(&image, 0), image.pixels.len() - 4 * 6);
}

#[test]
fn each_bar_can_be_hidden() {
	let bars = Bars {
		has_top: false,
		thickness_px: 2,
		length_px: 5,
		shape: Shape::Sharp,
		outline: without_outline(),
		..Bars::default()
	};
	let image = render_crosshair(&only_bars(bars), 1.0);
	assert_eq!(count(&image, WHITE_PIXEL), 3 * 2 * 5);
	let upper_half = &image.pixels[..image.side_length * (image.side_length / 2 - 1)];
	assert!(upper_half.iter().all(|pixel| *pixel == 0));
}

#[test]
fn the_image_is_symmetric() {
	let image = render_crosshair(&Crosshair::default(), 1.5);
	let side = image.side_length;
	for row in 0..side {
		for column in 0..side {
			let pixel = image.pixels[row * side + column];
			assert_eq!(pixel, image.pixels[row * side + side - 1 - column]);
			assert_eq!(pixel, image.pixels[(side - 1 - row) * side + column]);
			assert_eq!(pixel, image.pixels[column * side + row]);
		}
	}
}

#[test]
fn the_scale_factor_enlarges_the_crosshair() {
	let dot = Dot {
		size_px: 4,
		shape: Shape::Sharp,
		outline: without_outline(),
		..Dot::default()
	};
	let image = render_crosshair(&only_dot(dot), 1.5);
	assert_eq!(image.visible_size(), (6, 6));
}

#[test]
fn opacity_is_premultiplied() {
	let dot = Dot {
		size_px: 2,
		color: Color::new(0xFF, 0x00, 0x00),
		shape: Shape::Sharp,
		opacity_percent: 50,
		outline: without_outline(),
		..Dot::default()
	};
	let image = render_crosshair(&only_dot(dot), 1.0);
	assert_eq!(count(&image, 0x8080_0000), 4);
}

#[test]
fn a_hidden_crosshair_is_transparent() {
	let crosshair = only_dot(Dot { is_shown: false, ..Dot::default() });
	let image = render_crosshair(&crosshair, 1.0);
	assert!(image.pixels.iter().all(|pixel| *pixel == 0));
	assert_eq!(image.visible_size(), (0, 0));
}

#[test]
fn the_gap_is_the_same_on_each_side() {
	for thickness_px in [1, 2, 3] {
		let bars = Bars {
			thickness_px,
			length_px: 6,
			gap_px: 12,
			shape: Shape::Sharp,
			outline: without_outline(),
			..Bars::default()
		};
		let image = render_crosshair(&only_bars(bars), 1.0);
		let expected = 2 * (12 + 6) + usize::from(thickness_px % 2 == 1);
		assert_eq!(image.visible_size(), (expected, expected), "{thickness_px}");
	}
}

#[test]
fn an_enlarged_image_repeats_each_pixel() {
	let image = CrosshairImage { side_length: 2, pixels: vec![1, 2, 3, 4] };
	let expected = vec![1, 1, 2, 2, 1, 1, 2, 2, 3, 3, 4, 4, 3, 3, 4, 4];
	assert_eq!(image.enlarged(2).pixels, expected);
}

#[test]
fn a_thumbnail_keeps_the_pixels_of_a_small_crosshair() {
	let crosshair = Crosshair::default();
	let thumbnail = render_thumbnail(&crosshair, 60, 1.0);
	assert_eq!(thumbnail, render_crosshair(&crosshair, 1.0));
}

#[test]
fn a_thumbnail_reduces_a_large_crosshair() {
	let bars = Bars { length_px: 50, gap_px: 50, thickness_px: 1, ..Bars::default() };
	let thumbnail = render_thumbnail(&only_bars(bars), 40, 1.0);
	assert_eq!(thumbnail.side_length, 40);
	assert!(thumbnail.pixels.iter().any(|pixel| *pixel != 0));
}
