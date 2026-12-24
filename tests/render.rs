use deadeye::crosshair::{Bars, Color, Crosshair, Dot, Outline, Shape};
use deadeye::render::{CrosshairImage, bar_edges, render_crosshair, render_silhouette};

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
	assert_eq!(image.visible_area(), (1..5, 1..5));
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
	assert_eq!(image.visible_area(), (1..7, 1..7));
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
	assert_eq!(image.visible_area(), (0..0, 0..0));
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
		let (columns, rows) = image.visible_area();
		assert_eq!((columns.len(), rows.len()), (expected, expected), "{thickness_px}");
	}
}

#[test]
fn an_enlarged_image_repeats_each_pixel() {
	let image = CrosshairImage { side_length: 2, pixels: vec![1, 2, 3, 4] };
	let expected = vec![1, 1, 2, 2, 1, 1, 2, 2, 3, 3, 4, 4, 3, 3, 4, 4];
	assert_eq!(image.enlarged(2).pixels, expected);
}

#[test]
fn a_silhouette_shows_every_part_in_one_color() {
	let red = Color::new(0xFF, 0x00, 0x00);
	let bars = Bars { color: red, opacity_percent: 20, ..Bars::default() };
	let crosshair = Crosshair { bars, ..Crosshair::default() };
	let white = Bars { outline: without_outline(), ..Bars::default() };
	let expected = Crosshair {
		bars: white,
		dot: Dot { outline: without_outline(), ..Dot::default() },
		..Crosshair::default()
	};
	assert_eq!(
		render_silhouette(&crosshair, Color::WHITE, 60, 1.0),
		render_crosshair(&expected, 1.0)
	);
}

#[test]
fn a_silhouette_shrinks_a_large_crosshair_with_sharp_edges() {
	let bars = Bars {
		length_px: 50,
		gap_px: 50,
		thickness_px: 1,
		shape: Shape::Sharp,
		..Bars::default()
	};
	let image = render_silhouette(&only_bars(bars), Color::WHITE, 40, 1.0);
	assert!(image.side_length <= 40, "{}", image.side_length);
	assert!(count(&image, WHITE_PIXEL) > 0);
	assert_eq!(count(&image, WHITE_PIXEL) + count(&image, 0), image.pixels.len());
}

#[test]
fn the_edges_of_a_bar_match_its_pixels() {
	for (thickness_px, gap_px, scale_factor) in [(1, 6, 1.0), (2, 0, 1.0), (3, 5, 1.5)]
	{
		let bars = Bars {
			thickness_px,
			gap_px,
			length_px: 4,
			shape: Shape::Sharp,
			outline: without_outline(),
			has_top: false,
			has_bottom: false,
			has_left: false,
			..Bars::default()
		};
		let image = render_crosshair(&only_bars(bars), scale_factor);
		let edges = bar_edges(&bars, scale_factor);
		let (columns, rows) = image.visible_area();
		let from_center = |index: usize| index as f32 - image.side_length as f32 / 2.0;
		assert_eq!(edges.inner, from_center(columns.start), "{thickness_px}");
		assert_eq!(edges.outer, from_center(columns.end), "{thickness_px}");
		assert_eq!(edges.half_thickness, from_center(rows.end), "{thickness_px}");
	}
}
