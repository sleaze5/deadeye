use crate::crosshair::Color;

const DEGREES_PER_SECTOR: f32 = 60.0;

/// A color as the axes of a color picker.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hsv {
	/// From 0 to 360.
	pub hue_degrees: f32,
	/// From 0 to 1.
	pub saturation: f32,
	/// The brightness from 0 to 1.
	pub value: f32,
}

impl From<Color> for Hsv {
	fn from(color: Color) -> Self {
		let [red, green, blue] = [color.red, color.green, color.blue]
			.map(|channel| f32::from(channel) / 255.0);
		let brightest = color.red.max(color.green).max(color.blue);
		let value = f32::from(brightest) / 255.0;
		let chroma = value - red.min(green).min(blue);
		if chroma == 0.0 {
			return Self { value, ..Self::default() };
		}
		let sector = if brightest == color.red {
			((green - blue) / chroma).rem_euclid(6.0)
		} else if brightest == color.green {
			(blue - red) / chroma + 2.0
		} else {
			(red - green) / chroma + 4.0
		};
		Self {
			hue_degrees: sector * DEGREES_PER_SECTOR,
			saturation: chroma / value,
			value,
		}
	}
}

impl From<Hsv> for Color {
	fn from(hsv: Hsv) -> Self {
		#[expect(
			clippy::cast_possible_truncation,
			clippy::cast_sign_loss,
			reason = "The value is from 0 to 1."
		)]
		let channel = |offset: f32| {
			let sector =
				(offset + hsv.hue_degrees / DEGREES_PER_SECTOR).rem_euclid(6.0);
			let distance = sector.min(4.0 - sector).clamp(0.0, 1.0);
			let value = hsv.value * (1.0 - hsv.saturation * distance);
			(value.clamp(0.0, 1.0) * 255.0).round() as u8
		};
		Self::new(channel(5.0), channel(3.0), channel(1.0))
	}
}
