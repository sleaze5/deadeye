use std::sync::Arc;

use deadeye::crosshair::{Crosshair, Offset};
use deadeye::messages::Action;
use deadeye::render::{CrosshairImage, render_crosshair};
use deadeye::settings::PreviewBackground;
use gpui::{Context, Div, Pixels, RenderImage, Role, Window, div, img, prelude::*, px};
use image::{Frame, ImageBuffer, Rgba};

use super::controls::{
	Panel, button, card, card_header, disabled_button, muted_text, row, segmented,
	switch,
};
use super::{SettingsWindow, icons, theme};

const BACKGROUNDS: [PreviewBackground; 2] =
	[PreviewBackground::Dark, PreviewBackground::Light];
const BACKGROUND_LABELS: [&str; 2] = ["Dark", "Light"];
const MAX_ZOOM: usize = 12;

/// The image of the preview, which only a change of the crosshair or the window
/// renders again.
pub(super) struct PreviewImage {
	source: PreviewSource,
	image: Arc<RenderImage>,
	side_length: Pixels,
	zoom: usize,
	visible_size: (usize, usize),
}

#[derive(Clone, Copy, PartialEq)]
struct PreviewSource {
	crosshair: Crosshair,
	crosshair_scale: f32,
	window_scale: f32,
	available: Pixels,
}

impl SettingsWindow {
	pub(super) fn render_preview(
		&mut self,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Panel {
		let background = self.state.settings.preview_background;
		let selected =
			BACKGROUNDS.iter().position(|option| *option == background).unwrap_or(0);
		let background_choice = segmented(
			"preview-background",
			"Background of the preview",
			&BACKGROUND_LABELS,
			selected,
			|settings_window: &mut Self, index, _| {
				settings_window.send(Action::SetPreviewBackground {
					background: BACKGROUNDS[index],
				});
			},
			cx,
		);
		let background_color = match background {
			PreviewBackground::Dark => theme::preview_dark(),
			PreviewBackground::Light => theme::preview_light(),
		};
		let preview = self.preview_image(window);
		let (width, height) = preview.visible_size;
		let description = if width == 0 {
			"Nothing to show. Turn on the bars or the dot.".to_owned()
		} else if preview.zoom > 1 {
			format!("{width} × {height} px, enlarged {}×", preview.zoom)
		} else {
			format!("{width} × {height} px")
		};
		let picture = div()
			.id("preview")
			.role(Role::Image)
			.aria_label(format!("The crosshair. {description}"))
			.flex()
			.items_center()
			.justify_center()
			.w_full()
			.h(theme::PREVIEW_HEIGHT)
			.rounded(theme::RADIUS)
			.border_1()
			.border_color(theme::border())
			.bg(background_color)
			.overflow_hidden()
			.child(img(Arc::clone(&preview.image)).size(preview.side_length));
		card(card_header(
			&self.icon_font,
			icons::PREVIEW,
			"Preview",
			Some(background_choice.into_any_element()),
		))
		.child(picture)
		.child(muted_text(description))
		.child(self.render_history(cx))
		.child(self.render_visibility(cx))
	}

	fn render_history(&self, cx: &mut Context<Self>) -> Div {
		let undo = if self.history.can_undo() {
			button("undo", "Undo")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.undo(cx);
				}))
				.into_any_element()
		} else {
			disabled_button("undo-disabled", "Undo", "Nothing to undo")
				.into_any_element()
		};
		let redo = if self.history.can_redo() {
			button("redo", "Redo")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.redo(cx);
				}))
				.into_any_element()
		} else {
			disabled_button("redo-disabled", "Redo", "Nothing to redo")
				.into_any_element()
		};
		let default = Crosshair::default();
		let reset = if self.state.crosshair == default {
			disabled_button(
				"reset-disabled",
				"Reset",
				"The profile already has the default crosshair",
			)
			.into_any_element()
		} else {
			button("reset", "Reset")
				.on_click(cx.listener(move |settings_window, _, _, cx| {
					settings_window.edit_crosshair(default, true, cx);
				}))
				.into_any_element()
		};
		div().flex().flex_wrap().gap_2().child(undo).child(redo).child(reset)
	}

	fn render_visibility(&self, cx: &mut Context<Self>) -> Div {
		let is_shown = self.state.is_crosshair_shown;
		row(
			"Crosshair",
			switch("show-crosshair", "Show the crosshair on the monitor", is_shown)
				.on_click(cx.listener(move |settings_window, _, _, _| {
					settings_window.send(Action::ShowCrosshair { is_shown: !is_shown });
				})),
		)
	}

	fn preview_image(&mut self, window: &mut Window) -> &PreviewImage {
		let source = PreviewSource {
			// The preview does not show the position, so a move keeps the image.
			crosshair: Crosshair { offset: Offset::default(), ..self.state.crosshair },
			crosshair_scale: self.state.scale_factor,
			window_scale: window.scale_factor(),
			available: theme::PREVIEW_HEIGHT.to_pixels(window.rem_size()),
		};
		let is_current =
			self.preview.as_ref().is_some_and(|preview| preview.source == source);
		if !is_current {
			let outdated = self.preview.take();
			if let Some(outdated) = outdated {
				// If the atlas keeps the old image, only its memory is lost.
				let _ = window.drop_image(outdated.image);
			}
		}
		self.preview.get_or_insert_with(|| PreviewImage::render(source))
	}
}

impl PreviewImage {
	fn render(source: PreviewSource) -> Self {
		let crosshair_image =
			render_crosshair(&source.crosshair, source.crosshair_scale);
		let available = f32::from(source.available) * source.window_scale;
		#[expect(
			clippy::cast_possible_truncation,
			clippy::cast_sign_loss,
			reason = "The quotient of two lengths is positive and small."
		)]
		let fitting_zoom = (available / crosshair_image.side_length as f32) as usize;
		let zoom = fitting_zoom.clamp(1, MAX_ZOOM);
		let side = crosshair_image.side_length * zoom;
		Self {
			source,
			image: Arc::new(enlarge(&crosshair_image, zoom)),
			side_length: px(side as f32 / source.window_scale),
			zoom,
			visible_size: crosshair_image.visible_size(),
		}
	}
}

/// Repeats each pixel, because GPUI would blur an enlarged image.
fn enlarge(image: &CrosshairImage, zoom: usize) -> RenderImage {
	let side = image.side_length * zoom;
	let bytes: Vec<u8> = (0..side * side)
		.flat_map(|index| {
			let (column, row) = (index % side / zoom, index / side / zoom);
			to_straight_bgra(image.pixels[row * image.side_length + column])
		})
		.collect();
	let side = u32::try_from(side).unwrap_or_default();
	let buffer: ImageBuffer<Rgba<u8>, Vec<u8>> =
		ImageBuffer::from_raw(side, side, bytes).unwrap_or_default();
	RenderImage::new([Frame::new(buffer)])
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
