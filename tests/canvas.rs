use deadeye::canvas::{Area, Canvas};
use deadeye::crosshair::Color;
use deadeye::render::CrosshairImage;

const WIDTH: usize = 10;
const RED: Color = Color::new(0xFF, 0x00, 0x00);
const RED_PIXEL: u32 = 0xFFFF_0000;
const WHITE_PIXEL: u32 = 0xFFFF_FFFF;
const WHOLE: Area = Area { left: 0.0, top: 0.0, width: 10.0, height: 10.0 };

fn alpha(pixel: u32) -> u32 {
	pixel >> 24
}

#[test]
fn a_shape_without_a_radius_fills_exactly_its_area() {
	let mut pixels = vec![0; WIDTH * WIDTH];
	let area = Area { left: 2.0, top: 3.0, width: 4.0, height: 5.0 };
	Canvas::new(&mut pixels, WIDTH).fill(area, 0.0, RED);
	assert_eq!(pixels.iter().filter(|pixel| **pixel == RED_PIXEL).count(), 4 * 5);
	assert_eq!(pixels.iter().filter(|pixel| **pixel == 0).count(), 100 - 4 * 5);
}

#[test]
fn a_round_corner_is_smooth() {
	let mut pixels = vec![0; WIDTH * WIDTH];
	Canvas::new(&mut pixels, WIDTH).fill(WHOLE, 5.0, RED);
	assert_eq!(pixels[0], 0);
	assert_eq!(pixels[5 * WIDTH + 5], RED_PIXEL);
	assert!(pixels.iter().any(|pixel| (1..255).contains(&alpha(*pixel))));
}

#[test]
fn a_shape_past_the_edge_stays_in_the_picture() {
	let mut pixels = vec![0; WIDTH * WIDTH];
	let area = Area { left: 6.0, top: 6.0, width: 20.0, height: 20.0 };
	Canvas::new(&mut pixels, WIDTH).fill(area, 0.0, RED);
	assert_eq!(pixels.iter().filter(|pixel| **pixel == RED_PIXEL).count(), 4 * 4);
}

#[test]
fn an_image_covers_the_background_around_its_center() {
	let mut pixels = vec![RED_PIXEL; WIDTH * WIDTH];
	let image = CrosshairImage { side_length: 2, pixels: vec![WHITE_PIXEL, 0, 0, 0] };
	Canvas::new(&mut pixels, WIDTH).draw_image(&image, 5, 5);
	assert_eq!(pixels[4 * WIDTH + 4], WHITE_PIXEL);
	assert_eq!(pixels[4 * WIDTH + 5], RED_PIXEL);
}

#[test]
fn a_cut_out_gives_text_its_alpha_back() {
	let mut pixels = vec![0x00FF_FFFF; WIDTH * WIDTH];
	Canvas::new(&mut pixels, WIDTH).cut_out(WHOLE, 5.0);
	assert_eq!(pixels[5 * WIDTH + 5], WHITE_PIXEL);
	assert_eq!(pixels[0], 0);
}
