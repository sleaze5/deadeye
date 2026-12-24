use deadeye::crosshair::{Bars, Color, Crosshair, Dot, Outline, Shape};
use deadeye::render::{CrosshairImage, bar_edges, render_crosshair, render_thumbnail};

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
	for is_angled in [false, true] {
		let bars = Bars { is_angled, ..Bars::default() };
		let image = render_crosshair(&Crosshair { bars, ..Crosshair::default() }, 1.5);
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
fn a_thumbnail_keeps_the_color_of_each_part() {
	let thumbnail_of = |bar_color, dot_color, opacity_percent| {
		let bars = Bars { color: bar_color, opacity_percent, ..Bars::default() };
		let dot = Dot { color: dot_color, opacity_percent, ..Dot::default() };
		render_thumbnail(&Crosshair { bars, dot, ..Crosshair::default() }, 60, 1.0)
	};
	let (green, pink) = (Color::new(0x00, 0xFF, 0x7F), Color::new(0xA3, 0x53, 0x77));
	let bars = Bars { color: green, outline: without_outline(), ..Bars::default() };
	let dot = Dot { color: pink, outline: without_outline(), ..Dot::default() };
	let expected =
		render_crosshair(&Crosshair { bars, dot, ..Crosshair::default() }, 1.0);
	assert_eq!(thumbnail_of(green, pink, 20), expected);
}

#[test]
fn a_thumbnail_lightens_only_a_color_that_is_too_dark() {
	let color_of = |color| {
		let dot = Dot { size_px: 8, shape: Shape::Sharp, color, ..Dot::default() };
		let image = render_thumbnail(&only_dot(dot), 60, 1.0);
		image.pixels[image.pixels.len() / 2 + image.side_length / 2] & 0x00FF_FFFF
	};
	assert_eq!(color_of(Color::BLACK), 0x006C_6C6C);
	assert_eq!(color_of(Color::new(0xFF, 0x00, 0x00)), 0x00FF_0000);
	let blue = color_of(Color::new(0x00, 0x00, 0xFF));
	assert!(blue & 0xFF == 0xFF && blue > 0xFF, "{blue:06X}");
}

#[test]
fn a_thumbnail_shrinks_a_large_crosshair_with_sharp_edges() {
	let bars = Bars {
		length_px: 50,
		gap_px: 50,
		thickness_px: 1,
		shape: Shape::Sharp,
		..Bars::default()
	};
	let image = render_thumbnail(&only_bars(bars), 40, 1.0);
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

#[test]
fn an_angled_bar_points_to_a_corner() {
	let hidden = Bars {
		has_top: false,
		has_bottom: false,
		has_left: false,
		has_right: false,
		is_angled: true,
		thickness_px: 2,
		gap_px: 4,
		length_px: 10,
		shape: Shape::Sharp,
		..Bars::default()
	};
	for (bars, is_right, is_upper) in [
		(Bars { has_top: true, ..hidden }, true, true),
		(Bars { has_right: true, ..hidden }, true, false),
		(Bars { has_bottom: true, ..hidden }, false, false),
		(Bars { has_left: true, ..hidden }, false, true),
	] {
		let image = render_crosshair(&only_bars(bars), 1.0);
		let (columns, rows) = image.visible_area();
		let middle = image.side_length / 2;
		assert_eq!(columns.start >= middle, is_right);
		assert_eq!(columns.end <= middle, !is_right);
		assert_eq!(rows.end <= middle, is_upper);
		assert_eq!(rows.start >= middle, !is_upper);
		assert_eq!(columns.len(), rows.len());
	}
}

#[test]
fn angled_bars_are_as_thick_as_straight_bars() {
	for thickness_px in 1..=6 {
		let area = |is_angled| {
			let bars = Bars {
				is_angled,
				thickness_px,
				length_px: 20,
				shape: Shape::Sharp,
				outline: without_outline(),
				..Bars::default()
			};
			let image = render_crosshair(&only_bars(bars), 1.0);
			image.pixels.iter().map(|pixel| (pixel >> 24) as f32 / 255.0).sum::<f32>()
		};
		let ratio = area(true) / area(false);
		assert!((ratio - 1.0).abs() < 0.035, "{thickness_px} px: {ratio}");
	}
}

#[test]
fn angled_bars_are_inside_the_image() {
	for (gap_px, thickness_px) in [(0, 20), (0, 1), (50, 1), (50, 20)] {
		let bars = Bars { is_angled: true, gap_px, thickness_px, ..Bars::default() };
		let image = render_crosshair(&only_bars(bars), 1.5);
		let (columns, rows) = image.visible_area();
		assert!(columns.start > 0 && columns.end < image.side_length);
		assert!(rows.start > 0 && rows.end < image.side_length);
	}
}

#[test]
fn a_dot_between_angled_bars_stays_sharp() {
	let red = Color::new(0xFF, 0x00, 0x00);
	let bars = Bars { is_angled: true, color: red, thickness_px: 1, ..Bars::default() };
	let dot = Dot {
		size_px: 4,
		shape: Shape::Sharp,
		outline: without_outline(),
		..Dot::default()
	};
	let image = render_crosshair(&Crosshair { bars, dot, ..Crosshair::default() }, 1.0);
	assert_eq!(count(&image, WHITE_PIXEL), 16);
}
