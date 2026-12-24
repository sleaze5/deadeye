use deadeye::messages::Action;
use deadeye::settings::PreviewBackground;
use gpui::{
	Context, Div, Pixels, Role, Size, Stateful, Window, WindowControlArea, div,
	prelude::*,
};

use super::assets::Icon;
use super::controls::{disabled_icon_button, icon_button, switch, text_tooltip};
use super::keyboard::Control;
use super::picture::{StageFrame, StageView};
use super::rail::selection_ring;
use super::{SettingsWindow, theme};

const BACKGROUNDS: [(PreviewBackground, &str); 5] = [
	(PreviewBackground::Dark, "Dark background"),
	(PreviewBackground::Light, "Light background"),
	(PreviewBackground::Sky, "Sky background"),
	(PreviewBackground::Sand, "Sand background"),
	(PreviewBackground::Grass, "Grass background"),
];

impl SettingsWindow {
	/// The crosshair, enlarged with sharp pixels.
	pub(super) fn render_stage(
		&mut self,
		stage_size: Size<Pixels>,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Stateful<Div> {
		let background = self.state.settings.preview_background;
		let text_color = theme::stage::text(background);
		let rem_size = window.rem_size();
		let top = (theme::STAGE_PADDING + theme::CONTROL_HEIGHT).to_pixels(rem_size);
		let bottom =
			(theme::STAGE_PADDING + theme::BACKGROUND_BAR_HEIGHT).to_pixels(rem_size);
		let free_height = stage_size.height - top - bottom;
		let frame = StageFrame {
			crosshair: self.state.crosshair,
			crosshair_scale: self.state.scale_factor,
			available: stage_size
				.width
				.min(free_height)
				.max(theme::CONTROL_HEIGHT.to_pixels(rem_size)),
			is_dragging: self.dragged_number.is_some(),
		};
		let StageView { picture, zoom, visible_size } =
			self.stage_picture.show(&frame, window);
		let (width, height) = visible_size;
		let is_empty = width == 0;
		let description = if is_empty {
			"Nothing to show. Turn on the bars or the dot.".to_owned()
		} else if zoom > 1 {
			format!("{width} × {height} px, enlarged {zoom}×")
		} else {
			format!("{width} × {height} px")
		};
		let picture = div()
			.id("crosshair")
			.role(Role::Image)
			.aria_label(format!("The crosshair. {description}"))
			.tooltip(text_tooltip(description.clone()))
			.when(!is_empty, |frame| frame.child(picture))
			.when(is_empty, |frame| frame.p_4().text_center().child(description));
		div()
			.id("stage")
			.relative()
			.flex_none()
			.w(stage_size.width)
			.h(stage_size.height)
			.rounded(theme::RADIUS_LARGE)
			.bg(theme::stage::background(background))
			.text_color(text_color)
			.overflow_hidden()
			.child(
				div()
					.absolute()
					.top(top)
					.bottom(bottom)
					.left_0()
					.right_0()
					.flex()
					.items_center()
					.justify_center()
					.child(picture),
			)
			.child(
				div()
					.absolute()
					.top_0()
					.left_0()
					.right_0()
					.flex()
					.items_center()
					.justify_between()
					.p(theme::STAGE_PADDING)
					.window_control_area(WindowControlArea::Drag)
					.child(self.render_history(cx))
					.child(self.render_visibility(cx)),
			)
			.child(
				div()
					.absolute()
					.bottom_0()
					.left_0()
					.right_0()
					.flex()
					.justify_center()
					.pb(theme::STAGE_PADDING)
					.child(self.render_backgrounds(window, cx)),
			)
	}

	fn render_history(&self, cx: &mut Context<Self>) -> Div {
		let undo = if self.history.can_undo() {
			icon_button("undo", Icon::Undo, "Undo")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.undo(cx);
				}))
				.into_any_element()
		} else {
			disabled_icon_button("undo-disabled", Icon::Undo, "Undo", "Nothing to undo")
				.into_any_element()
		};
		let redo = if self.history.can_redo() {
			icon_button("redo", Icon::Redo, "Redo")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.redo(cx);
				}))
				.into_any_element()
		} else {
			disabled_icon_button("redo-disabled", Icon::Redo, "Redo", "Nothing to redo")
				.into_any_element()
		};
		// Without occlusion, a press would drag the window.
		div().flex().gap_2().occlude().child(undo).child(redo)
	}

	fn render_visibility(&self, cx: &mut Context<Self>) -> Div {
		let is_shown = self.state.is_crosshair_shown;
		div()
			.flex()
			.items_center()
			.gap_3()
			.occlude()
			.font_weight(theme::WEIGHT_STRONG)
			.child("Show in game")
			.child(
				switch("show-crosshair", "Show the crosshair in the game", is_shown)
					.on_click(cx.listener(move |settings_window, _, _, _| {
						settings_window
							.send(Action::ShowCrosshair { is_shown: !is_shown });
					})),
			)
	}

	fn render_backgrounds(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Stateful<Div> {
		let selected = self.state.settings.preview_background;
		let radius = theme::BACKGROUND_SWATCH_SIZE * 0.5;
		let bar_radius = theme::BACKGROUND_BAR_HEIGHT * 0.5;
		div()
			.id("backgrounds")
			.role(Role::RadioGroup)
			.aria_label("Background of the preview")
			.flex()
			.items_center()
			.gap_3()
			.h(theme::BACKGROUND_BAR_HEIGHT)
			.px(bar_radius - radius)
			.rounded(bar_radius)
			.bg(theme::control())
			.children(BACKGROUNDS.map(|(background, name)| {
				let is_selected = background == selected;
				Control::new(name, Role::RadioButton, name, |swatch| {
					swatch
						.aria_selected(is_selected)
						.size(theme::BACKGROUND_SWATCH_SIZE)
						.rounded(radius)
						.bg(theme::stage::background(background))
						.cursor_pointer()
						.tooltip(text_tooltip(name))
						.when(is_selected, |swatch| {
							swatch.child(selection_ring(
								radius.to_pixels(window.rem_size()),
								theme::text(),
							))
						})
				})
				.on_click(cx.listener(
					move |settings_window, _, _, _| {
						settings_window
							.send(Action::SetPreviewBackground { background });
					},
				))
			}))
	}
}
