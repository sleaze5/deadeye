use std::cell::RefCell;
use std::rc::Rc;

use deadeye::messages::Action;
use deadeye::settings::PreviewBackground;
use gpui::{
	App, Bounds, Context, ContentMask, Corners, Div, Hsla, PathBuilder, Pixels, Point,
	Rgba, Role, ShapedLine, SharedString, Size, Stateful, TextAlign, TextRun, Window,
	canvas, div, fill, point, prelude::*, px, size,
};

use super::assets::Icon;
use super::controls::{MenuPlacement, MenuSetup, SelectOption, icon};
use super::keyboard::Control;
use super::measurement::{Measurement, measure};
use super::picture::{Preview, PreviewFrame, PreviewImage, PreviewSize};
use super::position::monitor_size;
use super::{MenuId, SettingsWindow, theme};

const BACKGROUNDS: [(PreviewBackground, &str); 5] = [
	(PreviewBackground::Dark, "Dark"),
	(PreviewBackground::Light, "Light"),
	(PreviewBackground::Sky, "Sky"),
	(PreviewBackground::Sand, "Sand"),
	(PreviewBackground::Grass, "Grass"),
];
const LINE_WIDTH: Pixels = px(1.0);
/// Lines closer than this would look like a surface.
const MIN_LINE_DISTANCE: Pixels = px(5.0);
/// Numbers closer than this would touch.
const MIN_NUMBER_DISTANCE: Pixels = px(72.0);
/// The crosshair pixels between two numbers of a ruler.
const NUMBER_STEPS: [i32; 7] = [1, 2, 4, 8, 16, 32, 64];
const TICK_LENGTH: Pixels = px(4.0);
const LONG_TICK_LENGTH: Pixels = px(7.0);
const EXTENT_WIDTH: Pixels = px(3.0);
/// Half of the short line at each end of a measurement.
const MEASUREMENT_END: Pixels = px(6.0);

/// All that one frame of the viewport shows.
struct Scene {
	preview: PreviewImage,
	background: PreviewBackground,
	measurement: Option<Measurement>,
	/// The rulers cover the left and the top edge.
	ruler: Size<Pixels>,
	/// The center of the monitor, on a whole pixel of the window.
	center: Point<Pixels>,
	/// The width of one crosshair pixel.
	pixel_width: Pixels,
	number_step: i32,
}

impl SettingsWindow {
	/// The enlarged pixels of the crosshair on a grid, between two rulers.
	pub(super) fn render_viewport(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Stateful<Div> {
		let crosshair = self.state.crosshair;
		let crosshair_scale = self.state.scale_factor;
		let background = self.state.settings.preview_background;
		let measurement = self
			.active_number
			.and_then(|field| measure(field, &crosshair, crosshair_scale));
		let is_dragging = self.is_dragging_number();
		let preview = Rc::clone(&self.preview);
		let entity = cx.entity_id();
		let ruler = size(theme::RULER_WIDTH, theme::RULER_HEIGHT)
			.map(|length| length.to_pixels(window.rem_size()));
		let shown = canvas(
			move |bounds, window, _| {
				let free = bounds.size - ruler;
				let frame = PreviewFrame {
					crosshair,
					crosshair_scale,
					available: free.width.min(free.height).max(px(1.0)),
					is_dragging,
				};
				let preview = show_preview(&preview, &frame, entity, window);
				Scene::new(preview, background, measurement, ruler, bounds, window)
			},
			|bounds, scene, window, cx| scene.paint(bounds, window, cx),
		);
		let has_pixels = crosshair.bars.is_any_visible() || crosshair.dot.is_shown;
		let description = if has_pixels {
			let PreviewSize { zoom, visible_columns, visible_rows, .. } =
				self.preview.borrow().size();
			let (width, height) = (visible_columns.len(), visible_rows.len());
			format!("The crosshair, {width} × {height} px, enlarged {zoom}×")
		} else {
			"Nothing to show. Turn on the bars or the dot.".to_owned()
		};
		div()
			.id("viewport")
			.role(Role::Image)
			.aria_label(description.clone())
			.relative()
			.flex_1()
			.min_h_0()
			.min_w_0()
			.overflow_hidden()
			.child(shown.size_full())
			.when(!has_pixels, |viewport| {
				viewport.child(
					div()
						.absolute()
						.inset_0()
						.flex()
						.items_center()
						.justify_center()
						.p(theme::RULER_WIDTH)
						.text_center()
						.text_color(empty_text_color(background))
						.child(description),
				)
			})
	}

	/// The facts about the viewport, and the background behind the crosshair.
	pub(super) fn render_status_strip(
		&self,
		width: Pixels,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let has_space_for =
			|needed: gpui::Rems| width >= needed.to_pixels(window.rem_size());
		let PreviewSize { zoom, visible_columns, visible_rows, .. } =
			self.preview.borrow().size();
		let crosshair_size =
			format!("{} × {} px", visible_columns.len(), visible_rows.len());
		let monitor = self
			.active_monitor()
			.filter(|_| has_space_for(theme::MONITOR_STATUS_MIN_WIDTH))
			.map(|monitor| {
				status(monitor.display_name.clone(), monitor_size(monitor)).border_l_1()
			});
		div()
			.flex()
			.flex_none()
			.h(theme::STATUS_STRIP_HEIGHT)
			.border_t_1()
			.border_color(theme::separator())
			.text_size(theme::TEXT_SMALL)
			.child(self.render_background_select(window, cx))
			.child(status("Size", crosshair_size).border_r_1())
			.when(has_space_for(theme::ZOOM_STATUS_MIN_WIDTH), |strip| {
				strip.child(status("Zoom", format!("{zoom}×")).border_r_1())
			})
			.child(div().flex_1())
			.children(monitor)
	}

	fn render_background_select(&self, window: &Window, cx: &mut Context<Self>) -> Div {
		let selected = self.state.settings.preview_background;
		let selected_index =
			BACKGROUNDS.iter().position(|(background, _)| *background == selected);
		let name = selected_index.map_or("", |index| BACKGROUNDS[index].1);
		let open_menu = self.open_menu_of(MenuId::Background);
		let trigger =
			Control::new("background", Role::ComboBox, "Background", |trigger| {
				trigger
					.aria_value(name)
					.aria_expanded(open_menu.is_some())
					.flex()
					.items_center()
					.gap_2()
					.h_full()
					.px(theme::PANE_PADDING)
					.border_r_1()
					.border_color(theme::separator())
					.cursor_pointer()
					.hover(|trigger| trigger.bg(theme::row_hover()))
					.child(div().text_color(theme::text_muted()).child("Background"))
					.child(name)
					.child(icon(
						Icon::ChevronDown,
						theme::SMALL_ICON_SIZE,
						theme::text_muted(),
					))
			})
			.focus_inside();
		let setup = MenuSetup {
			id: "background".into(),
			selected_index,
			options: BACKGROUNDS
				.map(|(background, name)| SelectOption {
					label: name.into(),
					swatch: Some(theme::viewport::colors(background).background),
					..SelectOption::default()
				})
				.into(),
			open_menu,
			placement: MenuPlacement::Above,
		};
		let on_select = |settings_window: &mut Self,
		                 index: usize,
		                 _: &mut Window,
		                 _: &mut Context<Self>| {
			let (background, _) = BACKGROUNDS[index];
			settings_window.send(Action::SetPreviewBackground { background });
		};
		Self::render_menu(MenuId::Background, trigger, setup, on_select, window, cx)
			.flex_none()
	}
}

/// Draws the window again when the size changed, because the status strip shows it.
fn show_preview(
	preview: &RefCell<Preview>,
	frame: &PreviewFrame,
	settings_window: gpui::EntityId,
	window: &mut Window,
) -> PreviewImage {
	let mut preview = preview.borrow_mut();
	let size_before = preview.size();
	let shown = preview.show(frame, window);
	if shown.size != size_before {
		window.on_next_frame(move |_, cx| cx.notify(settings_window));
	}
	shown
}

fn status(name: impl Into<SharedString>, value: String) -> Div {
	div()
		.flex()
		.flex_none()
		.items_center()
		.gap_2()
		.px(theme::PANE_PADDING)
		.border_color(theme::separator())
		.child(div().text_color(theme::text_muted()).child(name.into()))
		.child(value)
}

fn empty_text_color(background: PreviewBackground) -> Rgba {
	match background {
		PreviewBackground::Dark => theme::text_muted(),
		_ => theme::viewport::colors(background).mark,
	}
}

impl Scene {
	fn new(
		preview: PreviewImage,
		background: PreviewBackground,
		measurement: Option<Measurement>,
		ruler: Size<Pixels>,
		bounds: Bounds<Pixels>,
		window: &Window,
	) -> Self {
		let window_scale = window.scale_factor();
		let snapped = |position: Pixels| {
			px((f32::from(position) * window_scale).round() / window_scale)
		};
		let center = point(
			snapped(bounds.left() + (bounds.size.width + ruler.width) / 2.0),
			snapped(bounds.top() + (bounds.size.height + ruler.height) / 2.0),
		);
		let pixel_width = px(preview.size.zoom as f32 / window_scale);
		let number_step = NUMBER_STEPS
			.into_iter()
			.find(|step| pixel_width * *step as f32 >= MIN_NUMBER_DISTANCE)
			.unwrap_or(NUMBER_STEPS[NUMBER_STEPS.len() - 1]);
		Self {
			preview,
			background,
			measurement,
			ruler,
			center,
			pixel_width,
			number_step,
		}
	}

	fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
		window.with_content_mask(Some(ContentMask { bounds }), |window| {
			window.paint_quad(fill(bounds, self.colors().background));
			self.paint_grid(bounds, window);
			self.paint_crosshair(window);
			if let Some(measurement) = &self.measurement {
				self.paint_measurement(measurement, window, cx);
			}
			self.paint_rulers(bounds, window, cx);
		});
	}

	fn colors(&self) -> theme::viewport::Colors {
		theme::viewport::colors(self.background)
	}

	/// The lines between two crosshair pixels that are in view, as distances from the
	/// center.
	fn lines(&self, bounds: Bounds<Pixels>) -> impl Iterator<Item = (i32, bool)> {
		let half_length = bounds.size.width.max(bounds.size.height) / 2.0;
		#[expect(
			clippy::cast_possible_truncation,
			reason = "A window is only some thousand pixels wide."
		)]
		let line_count = (half_length / self.pixel_width).ceil() as i32;
		let step = if self.pixel_width >= MIN_LINE_DISTANCE {
			1
		} else {
			(self.number_step / 4).max(1)
		};
		let number_step = self.number_step;
		(-line_count..=line_count)
			.filter(move |line| line % step == 0)
			.map(move |line| (line, line % number_step == 0))
	}

	fn paint_grid(&self, bounds: Bounds<Pixels>, window: &mut Window) {
		let colors = self.colors();
		let mut lines: Vec<_> = self.lines(bounds).collect();
		// The major lines cover the others where they cross.
		lines.sort_by_key(|(_, is_major)| *is_major);
		for (line, is_major) in lines {
			let color = if is_major { colors.grid_major } else { colors.grid };
			let distance = self.pixel_width * line as f32;
			let column = Bounds {
				origin: point(self.center.x + distance, bounds.top()),
				size: size(LINE_WIDTH, bounds.size.height),
			};
			let row = Bounds {
				origin: point(bounds.left(), self.center.y + distance),
				size: size(bounds.size.width, LINE_WIDTH),
			};
			window.paint_quad(fill(column, color));
			window.paint_quad(fill(row, color));
		}
	}

	fn paint_crosshair(&self, window: &mut Window) {
		let PreviewImage { image, side_length, size: preview_size } = &self.preview;
		// The overlay rounds half of an odd size down too.
		let half = self.pixel_width * (preview_size.side_length / 2) as f32;
		let bounds = Bounds {
			origin: self.center - point(half, half),
			size: size(*side_length, *side_length),
		};
		// Without the image, the grid and the rulers still show the size.
		let _ = window.paint_image(
			bounds,
			bounds,
			Corners::default(),
			image.clone(),
			0,
			false,
		);
	}

	fn paint_measurement(
		&self,
		measurement: &Measurement,
		window: &mut Window,
		cx: &mut App,
	) {
		let color = self.colors().mark;
		// The center of an odd crosshair is the middle of a pixel.
		let middle = (self.preview.size.side_length % 2) as f32 / 2.0;
		let place = |position: Point<f32>| {
			self.center
				+ position.map(|distance| self.pixel_width * (distance + middle))
		};
		let (start, end) = (place(measurement.start), place(measurement.end));
		let away = |distance: Pixels| measurement.away.map(|share| distance * share);
		paint_line(start, end, color, window);
		for corner in [start, end] {
			let end_mark = away(MEASUREMENT_END);
			paint_line(corner - end_mark, corner + end_mark, color, window);
		}
		let font_size = theme::TEXT_BODY.to_pixels(window.rem_size());
		let text = Label {
			text: measurement.text.clone().into(),
			font_size,
			line_height: font_size * theme::LINE_HEIGHT,
			weight: theme::WEIGHT_STRONG,
			color,
		};
		text.paint_beside(start + (end - start) * 0.5, measurement.away, window, cx);
	}

	fn paint_rulers(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
		let ruler = self.ruler;
		let top = Bounds { size: size(bounds.size.width, ruler.height), ..bounds };
		let left = Bounds { size: size(ruler.width, bounds.size.height), ..bounds };
		let corner = Bounds { size: ruler, ..bounds };
		for area in [top, left] {
			window.paint_quad(fill(area, theme::window_background()));
		}
		let PreviewSize { visible_columns, visible_rows, side_length, .. } =
			&self.preview.size;
		let half = side_length / 2;
		let extent = |visible: &std::ops::Range<usize>, center: Pixels| {
			let start =
				center + self.pixel_width * (visible.start as f32 - half as f32);
			(start, self.pixel_width * visible.len() as f32)
		};
		let (start, width) = extent(visible_columns, self.center.x);
		let columns = Bounds {
			origin: point(start, top.bottom() - EXTENT_WIDTH),
			size: size(width, EXTENT_WIDTH),
		};
		let (start, height) = extent(visible_rows, self.center.y);
		let rows = Bounds {
			origin: point(left.right() - EXTENT_WIDTH, start),
			size: size(EXTENT_WIDTH, height),
		};
		for area in [columns, rows] {
			window.paint_quad(fill(area, theme::viewport::ruler_extent()));
		}
		for (line, is_major) in self.lines(bounds) {
			let distance = self.pixel_width * line as f32;
			let (length, color) = if is_major {
				(LONG_TICK_LENGTH, theme::viewport::ruler_tick_major())
			} else {
				(TICK_LENGTH, theme::viewport::ruler_tick())
			};
			let (x, y) = (self.center.x + distance, self.center.y + distance);
			let column_tick = Bounds {
				origin: point(x, top.bottom() - length),
				size: size(LINE_WIDTH, length),
			};
			let row_tick = Bounds {
				origin: point(left.right() - length, y),
				size: size(length, LINE_WIDTH),
			};
			window.paint_quad(fill(column_tick, color));
			window.paint_quad(fill(row_tick, color));
			if is_major {
				self.paint_ruler_numbers(line, point(x, y), bounds, window, cx);
			}
		}
		window.paint_quad(fill(corner, theme::window_background()));
		let below = Bounds {
			origin: point(bounds.left(), top.bottom()),
			size: size(bounds.size.width, LINE_WIDTH),
		};
		let beside = Bounds {
			origin: point(left.right(), bounds.top()),
			size: size(LINE_WIDTH, bounds.size.height),
		};
		for line in [below, beside] {
			window.paint_quad(fill(line, theme::separator()));
		}
	}

	fn paint_ruler_numbers(
		&self,
		line: i32,
		position: Point<Pixels>,
		bounds: Bounds<Pixels>,
		window: &mut Window,
		cx: &mut App,
	) {
		let font_size = theme::TEXT_TINY.to_pixels(window.rem_size());
		let line_height = font_size * theme::LINE_HEIGHT;
		let color = if line == 0 { theme::text() } else { theme::text_low() };
		let text: SharedString = line.to_string().into();
		let label =
			Label { text, font_size, line_height, weight: theme::WEIGHT_TEXT, color };
		// A number at the edge of the viewport would lose a part.
		let is_whole = |position: Pixels, start: Pixels, end: Pixels| {
			(start + line_height..end - line_height).contains(&position)
		};
		if is_whole(position.x, bounds.left() + self.ruler.width, bounds.right()) {
			let above = bounds.top() + LINE_WIDTH;
			label.paint(point(position.x, above), TextAlign::Center, window, cx);
		}
		if is_whole(position.y, bounds.top() + self.ruler.height, bounds.bottom()) {
			let right = bounds.left() + self.ruler.width - LONG_TICK_LENGTH * 1.5;
			let middle = position.y - line_height / 2.0;
			label.paint(point(right, middle), TextAlign::Right, window, cx);
		}
	}
}

/// Upright and level lines cover whole pixels, so that they stay sharp.
fn paint_line(
	start: Point<Pixels>,
	end: Point<Pixels>,
	color: Rgba,
	window: &mut Window,
) {
	if start.x == end.x || start.y == end.y {
		let origin = point(start.x.min(end.x), start.y.min(end.y));
		let corner = point(start.x.max(end.x), start.y.max(end.y));
		let line = Bounds::from_corners(origin, corner + point(LINE_WIDTH, LINE_WIDTH));
		window.paint_quad(fill(line, color));
		return;
	}
	let mut path = PathBuilder::stroke(LINE_WIDTH);
	path.move_to(start);
	path.line_to(end);
	// A line that cannot be drawn is missing, and nothing else depends on it.
	if let Ok(path) = path.build() {
		window.paint_path(path, color);
	}
}

struct Label {
	text: SharedString,
	font_size: Pixels,
	line_height: Pixels,
	weight: gpui::FontWeight,
	color: Rgba,
}

impl Label {
	/// The alignment says which part of the text is at `origin.x`.
	fn paint(
		&self,
		origin: Point<Pixels>,
		align: TextAlign,
		window: &mut Window,
		cx: &mut App,
	) {
		let line = self.shape(window);
		let shift = match align {
			TextAlign::Left => px(0.0),
			TextAlign::Center => line.width() / 2.0,
			TextAlign::Right => line.width(),
		};
		self.paint_line(&line, point(origin.x - shift, origin.y), window, cx);
	}

	/// Paints the text next to a measurement through `middle`, on the side of `away`.
	fn paint_beside(
		&self,
		middle: Point<Pixels>,
		away: Point<f32>,
		window: &mut Window,
		cx: &mut App,
	) {
		let line = self.shape(window);
		let half = point(line.width() / 2.0, self.line_height / 2.0);
		let reach = half.x * away.x.abs() + half.y * away.y.abs();
		let distance = MEASUREMENT_END * 1.5 + reach;
		let center = middle + away.map(|share| distance * share);
		self.paint_line(&line, center - half, window, cx);
	}

	fn shape(&self, window: &Window) -> ShapedLine {
		let mut font = window.text_style().font();
		font.weight = self.weight;
		let run = TextRun {
			len: self.text.len(),
			font,
			color: Hsla::from(self.color),
			background_color: None,
			underline: None,
			strikethrough: None,
		};
		window.text_system().shape_line(self.text.clone(), self.font_size, &[run], None)
	}

	fn paint_line(
		&self,
		line: &ShapedLine,
		origin: Point<Pixels>,
		window: &mut Window,
		cx: &mut App,
	) {
		// A number that cannot be drawn is missing, and nothing else depends on it.
		let _ = line.paint(origin, self.line_height, TextAlign::Left, None, window, cx);
	}
}
