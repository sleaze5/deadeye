mod assets;
mod caption_buttons;
mod color_picker;
mod connection;
mod controls;
mod fields;
mod keyboard;
mod pages;
mod picture;
mod profile_panel;
mod rail;
mod sections;
mod shortcuts;
mod stage;
mod text_field;
pub mod theme;
mod value_field;

pub use assets::{MEDIUM_FONT, SEMIBOLD_FONT};

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashMap;
use std::process::ExitCode;
use std::rc::Rc;

use async_channel::Receiver;
use deadeye::crosshair::Crosshair;
use deadeye::history::History;
use deadeye::messages::{Action, Notification, State};
use deadeye::metadata;
use gpui::{
	App, Bounds, Context, Div, ElementId, FocusHandle, KeyDownEvent, Pixels, Point,
	Role, ScrollHandle, Size, Subscription, Task, TitlebarOptions, Window,
	WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px, relative,
	size,
};

use assets::{Assets, BOLD_FONT};
use caption_buttons::caption_bar;
use color_picker::ColorPicker;
use connection::Connection;
use controls::{OpenMenu, SelectEvent, scroll_indicator};
use fields::NumberField;
use keyboard::KeyboardNavigation;
use picture::{StagePicture, Thumbnails};
use profile_panel::ProfileForm;
use sections::Section;
use shortcuts::ShortcutRecorder;
use value_field::ValueEdit;

/// At a text size of 100%. The window grows with the text size of Windows.
const WINDOW_SIZE: Size<Pixels> = size(px(1190.0), px(816.0));
const MIN_WINDOW_SIZE: Size<Pixels> = size(px(480.0), px(560.0));

/// Runs until the user closes the window or the main process ends.
pub fn run() -> ExitCode {
	let notifications = connection::listen();
	let exit_code = Rc::new(Cell::new(ExitCode::SUCCESS));
	let exit_code_of_window = Rc::clone(&exit_code);
	gpui_platform::application().with_assets(Assets).run(move |cx: &mut App| {
		let fonts = [MEDIUM_FONT, SEMIBOLD_FONT, BOLD_FONT].map(Cow::Borrowed).into();
		if let Err(error) = cx.text_system().add_fonts(fonts) {
			deadeye::logging::write(
				"could not load the font",
				&[("error", &format!("{error:#}"))],
			);
		}
		cx.spawn(async move |cx| {
			let state = loop {
				match notifications.recv().await {
					Ok(Notification::StateChanged { state, .. }) => break state,
					Ok(Notification::WindowRequested) => {},
					Err(_) => {
						cx.update(|cx| cx.quit());
						return;
					},
				}
			};
			let options = cx.update(|cx| window_options(cx));
			let window = cx
				.open_window(options, |window, cx| {
					window.set_window_title(metadata::DISPLAY_NAME);
					cx.new(|cx| SettingsWindow::new(*state, notifications, window, cx))
				})
				.await;
			if let Err(error) = window {
				deadeye::logging::write(
					"could not open the settings window",
					&[("error", &format!("{error:#}"))],
				);
				exit_code_of_window.set(ExitCode::FAILURE);
				cx.update(|cx| cx.quit());
			}
		})
		.detach();
	});
	exit_code.get()
}

fn window_options(cx: &App) -> WindowOptions {
	let visible_size =
		cx.primary_display().map(|display| display.visible_bounds().size);
	let fitting = |wanted: Size<Pixels>| {
		let wanted = wanted.map(|length| length * crate::platform::text_scale_factor());
		visible_size.map_or(wanted, |visible| wanted.min(&visible))
	};
	WindowOptions {
		window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
			None,
			fitting(WINDOW_SIZE),
			cx,
		))),
		window_min_size: Some(fitting(MIN_WINDOW_SIZE)),
		titlebar: Some(TitlebarOptions {
			title: Some(metadata::DISPLAY_NAME.into()),
			appears_transparent: true,
			traffic_light_position: None,
		}),
		window_decorations: Some(WindowDecorations::Server),
		app_id: Some(metadata::IDENTIFIER.to_owned()),
		..WindowOptions::default()
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SelectId {
	ProfileMenu,
	Monitor,
}

/// What the inspector shows next to the stage.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
	Crosshair,
	Shortcuts,
	App,
}

pub struct SettingsWindow {
	connection: Connection,
	/// The state of the main process, with the edits of the crosshair that the main
	/// process does not know yet.
	state: State,
	history: History,
	failure: Option<String>,
	page: Page,
	open_section: Section,
	open_menu: Option<(SelectId, OpenMenu)>,
	focus_before_menu: Option<FocusHandle>,
	inspector_scroll: ScrollHandle,
	rail_scroll: ScrollHandle,
	track_bounds: HashMap<ElementId, Rc<Cell<Bounds<Pixels>>>>,
	dragged_number: Option<NumberField>,
	value_edit: Option<ValueEdit>,
	color_picker: Option<ColorPicker>,
	profile_form: Option<ProfileForm>,
	shortcut_recorder: ShortcutRecorder,
	stage_picture: StagePicture,
	thumbnails: Thumbnails,
	root_focus: FocusHandle,
	_notifications: Task<()>,
	_tab_navigation: Subscription,
}

impl SettingsWindow {
	fn new(
		state: State,
		notifications: Receiver<Notification>,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Self {
		window.set_rem_size(px(
			theme::BASE_TEXT_SIZE * crate::platform::text_scale_factor()
		));
		let inspector_scroll = ScrollHandle::new();
		let rail_scroll = ScrollHandle::new();
		cx.set_global(KeyboardNavigation::new(vec![
			inspector_scroll.clone(),
			rail_scroll.clone(),
		]));
		let root_focus = cx.focus_handle();
		window.focus(&root_focus, cx);
		let settings_window = Self {
			connection: Connection::default(),
			state,
			history: History::default(),
			failure: None,
			page: Page::Crosshair,
			open_section: Section::Bars,
			open_menu: None,
			focus_before_menu: None,
			inspector_scroll,
			rail_scroll,
			track_bounds: HashMap::new(),
			dragged_number: None,
			value_edit: None,
			color_picker: None,
			profile_form: None,
			shortcut_recorder: ShortcutRecorder::new(cx.focus_handle()),
			stage_picture: StagePicture::default(),
			thumbnails: Thumbnails::default(),
			root_focus,
			_notifications: Self::follow_notifications(notifications, window, cx),
			_tab_navigation: Self::follow_tab(cx),
		};
		settings_window.scroll_to_selected_profile();
		settings_window
	}

	fn follow_notifications(
		notifications: Receiver<Notification>,
		window: &Window,
		cx: &Context<Self>,
	) -> Task<()> {
		cx.spawn_in(window, async move |this, cx| {
			while let Ok(notification) = notifications.recv().await {
				let updated = this.update_in(cx, |settings_window, window, cx| {
					settings_window.follow_notification(notification, window, cx);
				});
				if updated.is_err() {
					return;
				}
			}
			cx.update(|_, cx| cx.quit()).ok();
		})
	}

	fn follow_tab(cx: &mut Context<Self>) -> Subscription {
		let this = cx.weak_entity();
		cx.intercept_keystrokes(move |event, window, cx| {
			let keystroke = &event.keystroke;
			// The recorder explains why Tab cannot be a shortcut.
			let is_recording = this
				.read_with(cx, |settings_window, _| settings_window.is_recording())
				.unwrap_or_default();
			if keystroke.key != "tab"
				|| keystroke.modifiers.control
				|| keystroke.modifiers.alt
				|| is_recording
			{
				cx.global_mut::<KeyboardNavigation>().show_focus();
				return;
			}
			cx.stop_propagation();
			this.update(cx, |settings_window, cx| {
				settings_window.close_menu(window, cx);
				settings_window.commit_value_edit(cx);
				cx.notify();
			})
			.ok();
			if keystroke.modifiers.shift {
				window.focus_prev(cx);
			} else {
				window.focus_next(cx);
			}
			cx.global_mut::<KeyboardNavigation>().show_focus();
		})
	}

	fn follow_notification(
		&mut self,
		notification: Notification,
		window: &Window,
		cx: &mut Context<Self>,
	) {
		match notification {
			Notification::WindowRequested => {
				cx.activate(true);
				window.activate_window();
			},
			Notification::StateChanged { state, reply } => {
				let last_request = state.last_request;
				self.follow_state(*state);
				let is_new_failure =
					reply.is_some() || last_request == self.connection.last_request();
				let failure = self.follow_reply(last_request, reply, cx);
				if is_new_failure {
					self.failure = failure;
				}
				cx.notify();
			},
		}
	}

	fn follow_state(&mut self, state: State) {
		let is_same_profile =
			state.settings.profile_name == self.state.settings.profile_name;
		let is_outdated = state.last_request < self.connection.last_request();
		if is_same_profile && is_outdated {
			// The main process has yet to read the newest edits.
			self.state = State { crosshair: self.state.crosshair, ..state };
			return;
		}
		if !is_same_profile {
			self.history = History::default();
			self.value_edit = None;
			self.dragged_number = None;
			self.color_picker = None;
			self.close_form_of_old_profile();
		}
		self.state = state;
		if !is_same_profile {
			self.scroll_to_selected_profile();
		}
	}

	fn scroll_to_selected_profile(&self) {
		let mut profiles = self.state.profiles.iter();
		if let Some(index) =
			profiles.position(|profile| profile.name == self.profile_name())
		{
			self.rail_scroll.scroll_to_item(index);
		}
	}

	fn send(&mut self, action: Action) -> u64 {
		self.connection.send(action)
	}

	fn profile_name(&self) -> &str {
		&self.state.settings.profile_name
	}

	/// Shows the edit at once. The last edit of a drag is final.
	fn edit_crosshair(
		&mut self,
		crosshair: Crosshair,
		is_final: bool,
		cx: &mut Context<Self>,
	) {
		if crosshair != self.state.crosshair || is_final {
			let before = self.state.crosshair;
			if crosshair != before || self.history.is_step_open() {
				self.history.record(before, is_final);
			}
			self.show_and_send(crosshair);
		}
		cx.notify();
	}

	fn undo(&mut self, cx: &mut Context<Self>) {
		if let Some(crosshair) = self.history.undo(self.state.crosshair) {
			self.show_and_send(crosshair);
			cx.notify();
		}
	}

	fn redo(&mut self, cx: &mut Context<Self>) {
		if let Some(crosshair) = self.history.redo(self.state.crosshair) {
			self.show_and_send(crosshair);
			cx.notify();
		}
	}

	fn show_and_send(&mut self, crosshair: Crosshair) {
		if crosshair == self.state.crosshair {
			return;
		}
		self.state.crosshair = crosshair;
		let profile_name = self.profile_name().to_owned();
		self.send(Action::EditCrosshair { profile_name, crosshair });
	}

	fn track_bounds(&mut self, id: ElementId) -> Rc<Cell<Bounds<Pixels>>> {
		Rc::clone(self.track_bounds.entry(id).or_default())
	}

	fn open_menu_of(&self, select: SelectId) -> Option<OpenMenu> {
		self.open_menu
			.as_ref()
			.filter(|(open_select, _)| *open_select == select)
			.map(|(_, menu)| menu.clone())
	}

	fn follow_select_event(
		&mut self,
		select: SelectId,
		event: SelectEvent,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Option<usize> {
		cx.notify();
		match event {
			SelectEvent::Open(highlighted_index) => {
				let menu = OpenMenu {
					highlighted_index,
					focus: cx.focus_handle(),
					scroll: ScrollHandle::new(),
				};
				menu.scroll.scroll_to_item(highlighted_index);
				self.focus_before_menu = window.focused(cx);
				window.focus(&menu.focus, cx);
				self.open_menu = Some((select, menu));
				None
			},
			SelectEvent::Highlight(index) => {
				if let Some((_, menu)) = &mut self.open_menu {
					menu.highlighted_index = index;
					menu.scroll.scroll_to_item(index);
				}
				None
			},
			SelectEvent::Close => {
				self.close_menu(window, cx);
				None
			},
			SelectEvent::Choose(index) => {
				self.close_menu(window, cx);
				Some(index)
			},
		}
	}

	fn close_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		self.open_menu = None;
		if let Some(focus) = self.focus_before_menu.take() {
			window.focus(&focus, cx);
		}
	}

	fn follow_history_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
		let keystroke = &event.keystroke;
		if !keystroke.modifiers.control || keystroke.modifiers.alt {
			return;
		}
		match (keystroke.key.as_str(), keystroke.modifiers.shift) {
			("z", false) => self.undo(cx),
			("y", false) | ("z", true) => self.redo(cx),
			_ => return,
		}
		cx.stop_propagation();
	}

	fn show_page(&mut self, page: Page, cx: &mut Context<Self>) {
		self.stop_recording();
		self.page = page;
		self.inspector_scroll.set_offset(Point::default());
		cx.notify();
	}

	fn render_inspector(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
		let content = div()
			.flex()
			.flex_col()
			.gap_2()
			.w_full()
			.min_h_full()
			// Leaves room for the focus ring of the first control.
			.pt(theme::RING_WIDTH + theme::RING_GAP)
			.px(theme::INSPECTOR_PADDING)
			.pb(theme::STAGE_MARGIN)
			.children(self.render_notices());
		let content = match self.page {
			Page::Crosshair => content
				.children(self.render_profile(window, cx))
				.children(self.render_sections(window, cx)),
			Page::Shortcuts => content.children(self.render_shortcuts_page(cx)),
			Page::App => content.children(self.render_app_page(cx)),
		};
		div()
			.relative()
			.flex_1()
			.min_h_0()
			.child(
				div()
					.id("inspector")
					.track_scroll(&self.inspector_scroll)
					.size_full()
					.overflow_y_scroll()
					.child(content),
			)
			.child(scroll_indicator(self.inspector_scroll.clone()))
	}

	/// The stage is left of the inspector, or above it in a narrow window.
	fn render_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
		let rem_size = window.rem_size();
		let viewport = window.viewport_size();
		let is_wide =
			viewport.width >= theme::WIDE_LAYOUT_MIN_WIDTH.to_pixels(rem_size);
		let margin = theme::STAGE_MARGIN.to_pixels(rem_size);
		let rail_width = theme::RAIL_WIDTH.to_pixels(rem_size);
		if is_wide {
			let inspector_width = theme::INSPECTOR_WIDTH.to_pixels(rem_size);
			let stage_size = size(
				viewport.width - rail_width - inspector_width,
				viewport.height - margin * 2.0,
			);
			div()
				.flex()
				.child(self.render_stage(stage_size, window, cx).my(margin))
				.child(
					div()
						.flex()
						.flex_none()
						.flex_col()
						.w(inspector_width)
						.h_full()
						.child(caption_bar(window))
						.child(self.render_inspector(window, cx)),
				)
		} else {
			let stage_size = size(
				viewport.width - rail_width - margin,
				viewport.height * theme::NARROW_STAGE_SHARE,
			);
			div()
				.flex()
				.flex_col()
				.child(caption_bar(window))
				.child(self.render_stage(stage_size, window, cx).my_2())
				.child(self.render_inspector(window, cx))
		}
	}
}

impl Render for SettingsWindow {
	fn render(
		&mut self,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> impl IntoElement {
		div()
			.id("root")
			.role(Role::Application)
			.aria_label(metadata::DISPLAY_NAME)
			.track_focus(&self.root_focus)
			.on_key_down(cx.listener(|settings_window, event, _, cx| {
				settings_window.follow_history_key(event, cx);
			}))
			.size_full()
			.capture_any_mouse_down(cx.listener(|settings_window, _, _, cx| {
				cx.global_mut::<KeyboardNavigation>().hide_focus();
				settings_window.commit_value_edit(cx);
				cx.notify();
			}))
			.flex()
			.bg(theme::window_background())
			.text_color(theme::text())
			.text_size(theme::TEXT_BODY)
			.font_family(theme::FONT)
			.font_weight(theme::WEIGHT_TEXT)
			.line_height(relative(theme::LINE_HEIGHT))
			.child(self.render_rail(window, cx))
			.child(self.render_content(window, cx).flex_1().min_w_0().h_full())
	}
}
