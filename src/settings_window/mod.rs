mod assets;
mod color_picker;
mod connection;
mod controls;
mod fields;
mod keyboard;
mod measurement;
mod notices;
mod picture;
mod position;
mod profile_forms;
mod profile_pane;
mod sections;
mod shortcuts;
mod text_field;
pub mod theme;
mod title_bar;
mod value_field;
mod viewport;

pub use assets::REGULAR_FONT;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::process::ExitCode;
use std::rc::Rc;
use std::sync::Arc;

use async_channel::Receiver;
use deadeye::crosshair::Crosshair;
use deadeye::history::History;
use deadeye::messages::{Action, Notification, State};
use deadeye::metadata;
use gpui::{
	App, Bounds, Context, Div, ElementId, FocusHandle, FontFeatures, KeyDownEvent,
	Pixels, Role, ScrollHandle, Size, Stateful, Subscription, Task, TitlebarOptions,
	Window, WindowBounds, WindowDecorations, WindowOptions, div, prelude::*, px,
	relative, size,
};

use assets::{Assets, MEDIUM_FONT};
use color_picker::ColorPicker;
use connection::Connection;
use controls::{MenuSetup, OpenMenu, SelectEvent, scroll_indicator, with_menu};
use fields::NumberField;
use keyboard::{Control, KeyboardNavigation};
use picture::{Preview, Silhouettes};
use profile_forms::ProfileForm;
use shortcuts::ShortcutRecorder;
use value_field::{NumberDrag, ValueEdit};

/// At a text size of 100%. The window grows with the text size of Windows.
const WINDOW_SIZE: Size<Pixels> = size(px(1320.0), px(720.0));
const MIN_WINDOW_SIZE: Size<Pixels> = size(px(560.0), px(560.0));

/// Runs until the user closes the window or the main process ends.
pub fn run() -> ExitCode {
	let notifications = connection::listen();
	let exit_code = Rc::new(Cell::new(ExitCode::SUCCESS));
	let exit_code_of_window = Rc::clone(&exit_code);
	gpui_platform::application().with_assets(Assets).run(move |cx: &mut App| {
		let fonts = [REGULAR_FONT, MEDIUM_FONT].map(Cow::Borrowed).into();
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
enum MenuId {
	App,
	Profile,
	Monitor,
	Background,
}

pub struct SettingsWindow {
	connection: Connection,
	/// The state of the main process, with the edits of the crosshair that the main
	/// process does not know yet.
	state: State,
	history: History,
	failure: Option<String>,
	open_menu: Option<(MenuId, OpenMenu)>,
	focus_before_menu: Option<FocusHandle>,
	property_scroll: ScrollHandle,
	profile_scroll: ScrollHandle,
	track_bounds: HashMap<ElementId, Rc<Cell<Bounds<Pixels>>>>,
	/// The number that the user changes, which the viewport measures.
	active_number: Option<NumberField>,
	number_drag: Option<NumberDrag>,
	value_edit: Option<ValueEdit>,
	color_picker: Option<ColorPicker>,
	profile_form: Option<ProfileForm>,
	shortcut_recorder: ShortcutRecorder,
	/// The viewport renders it after the layout, when its size is known.
	preview: Rc<RefCell<Preview>>,
	silhouettes: Silhouettes,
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
		let property_scroll = ScrollHandle::new();
		let profile_scroll = ScrollHandle::new();
		cx.set_global(KeyboardNavigation::new(vec![
			property_scroll.clone(),
			profile_scroll.clone(),
		]));
		let root_focus = cx.focus_handle();
		window.focus(&root_focus, cx);
		let settings_window = Self {
			connection: Connection::default(),
			state,
			history: History::default(),
			failure: None,
			open_menu: None,
			focus_before_menu: None,
			property_scroll,
			profile_scroll,
			track_bounds: HashMap::new(),
			active_number: None,
			number_drag: None,
			value_edit: None,
			color_picker: None,
			profile_form: None,
			shortcut_recorder: ShortcutRecorder::new(cx.focus_handle()),
			preview: Rc::default(),
			silhouettes: Silhouettes::default(),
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
			self.active_number = None;
			self.number_drag = None;
			self.value_edit = None;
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
			self.profile_scroll.scroll_to_item(index);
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

	fn open_menu_of(&self, id: MenuId) -> Option<OpenMenu> {
		self.open_menu
			.as_ref()
			.filter(|(open_id, _)| *open_id == id)
			.map(|(_, menu)| menu.clone())
	}

	/// A trigger with a menu, which calls `on_select` with the index of the option.
	fn render_menu(
		id: MenuId,
		trigger: Control,
		setup: MenuSetup,
		on_select: impl Fn(&mut Self, usize, &mut Window, &mut Context<Self>) + 'static,
		window: &Window,
		cx: &Context<Self>,
	) -> Div {
		let on_event = move |settings_window: &mut Self,
		                     event: SelectEvent,
		                     window: &mut Window,
		                     cx: &mut Context<Self>| {
			settings_window.follow_menu(id, event, window, cx);
			if let SelectEvent::Choose(index) = event {
				on_select(settings_window, index, window, cx);
			}
		};
		with_menu(trigger, setup, on_event, window, cx)
	}

	fn follow_menu(
		&mut self,
		id: MenuId,
		event: SelectEvent,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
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
				self.open_menu = Some((id, menu));
			},
			SelectEvent::Highlight(index) => {
				if let Some((_, menu)) = &mut self.open_menu {
					menu.highlighted_index = index;
					menu.scroll.scroll_to_item(index);
				}
			},
			SelectEvent::Close | SelectEvent::Choose(_) => self.close_menu(window, cx),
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

	fn render_properties(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
		div()
			.relative()
			.min_h_0()
			.child(
				div()
					.id("properties")
					.track_scroll(&self.property_scroll)
					.size_full()
					.overflow_y_scroll()
					.children(self.render_sections(window, cx)),
			)
			.child(scroll_indicator(self.property_scroll.clone()))
	}

	/// The viewport is left of the properties, or above them in a narrow window.
	fn render_content(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
		let rem_size = window.rem_size();
		let viewport = window.viewport_size();
		let free_width = viewport.width - theme::PROFILE_PANE_WIDTH.to_pixels(rem_size);
		let properties_width = properties_width(viewport, rem_size);
		let is_wide =
			viewport.width >= theme::WIDE_LAYOUT_MIN_WIDTH.to_pixels(rem_size);
		let properties = self.render_properties(window, cx);
		let status_width =
			if is_wide { free_width - properties_width } else { free_width };
		let view = div()
			.flex()
			.flex_col()
			.min_w_0()
			.min_h_0()
			.child(self.render_viewport(window, cx))
			.child(self.render_status_strip(status_width, window, cx));
		let notices = self.render_notices();
		if is_wide {
			let view = view.flex_1().w_full();
			let view_with_notices = div().flex().flex_1().flex_col().min_w_0().h_full();
			div().flex().child(view_with_notices.children(notices).child(view)).child(
				properties
					.flex_none()
					.w(properties_width)
					.h_full()
					.border_l_1()
					.border_color(theme::separator()),
			)
		} else {
			let view_height = viewport.height * theme::NARROW_VIEWPORT_SHARE;
			div()
				.flex()
				.flex_col()
				.children(notices)
				.child(view.flex_none().h(view_height))
				.child(
					properties.flex_1().border_t_1().border_color(theme::separator()),
				)
		}
	}

	fn render_root(&self, cx: &mut Context<Self>) -> Stateful<Div> {
		div()
			.id("root")
			.role(Role::Application)
			.aria_label(metadata::DISPLAY_NAME)
			.track_focus(&self.root_focus)
			.on_key_down(cx.listener(|settings_window, event, _, cx| {
				settings_window.follow_history_key(event, cx);
			}))
			.capture_any_mouse_down(cx.listener(|settings_window, _, _, cx| {
				cx.global_mut::<KeyboardNavigation>().hide_focus();
				settings_window.commit_value_edit(cx);
				cx.notify();
			}))
			.size_full()
			.bg(theme::window_background())
			.text_color(theme::text())
			.text_size(theme::TEXT_BODY)
			.font_family(theme::FONT)
			.font_features(tabular_digits())
			.font_weight(theme::WEIGHT_TEXT)
			.line_height(relative(theme::LINE_HEIGHT))
	}
}

/// Leaves a square to the grid of the viewport, as far as the limits of the pane allow.
fn properties_width(window: Size<Pixels>, rem_size: Pixels) -> Pixels {
	let [title_bar, status_strip, ruler_height, ruler_width, profiles, min, max] = [
		theme::TITLE_BAR_HEIGHT,
		theme::STATUS_STRIP_HEIGHT,
		theme::RULER_HEIGHT,
		theme::RULER_WIDTH,
		theme::PROFILE_PANE_WIDTH,
		theme::PROPERTY_PANE_MIN_WIDTH,
		theme::PROPERTY_PANE_MAX_WIDTH,
	]
	.map(|length| length.to_pixels(rem_size));
	let grid_length = window.height - title_bar - status_strip - ruler_height;
	(window.width - profiles - ruler_width - grid_length).clamp(min, max)
}

/// Digits of one width, so that a number does not move while it changes.
fn tabular_digits() -> FontFeatures {
	FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)]))
}

impl Render for SettingsWindow {
	fn render(
		&mut self,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> impl IntoElement {
		self.render_root(cx)
			.flex()
			.flex_col()
			.child(self.render_title_bar(window, cx))
			.child(
				div()
					.flex()
					.flex_1()
					.min_h_0()
					.child(self.render_profile_pane(window, cx))
					.child(self.render_content(window, cx).flex_1().min_w_0().h_full()),
			)
			.children(self.render_number_drag(window, cx))
	}
}
