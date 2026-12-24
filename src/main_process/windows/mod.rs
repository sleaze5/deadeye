mod events;
mod instance;
mod monitors;
mod native_window;
mod overlay;
mod shortcuts;
mod startup;
mod tray_icon;
mod tray_menu;

use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::mpsc::Receiver;
use std::{ptr, thread};

use deadeye::controller::{Controller, System};
use deadeye::crosshair::Crosshair;
use deadeye::messages::{Action, Monitor, Notification, Reply};
use deadeye::settings::{Settings, ShortcutAction};
use deadeye::{find_data_directory, logging};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::UI::Shell::NIN_SELECT;
use windows_sys::Win32::UI::WindowsAndMessaging::{
	AllowSetForegroundWindow, DefWindowProcW, DispatchMessageW, GetMessageW, KillTimer,
	MSG, RegisterWindowMessageW, SetTimer, WM_APP, WM_CONTEXTMENU, WM_HOTKEY,
	WM_QUERYENDSESSION, WM_TIMER, WM_USER, WS_OVERLAPPED,
};
use windows_sys::core::PCWSTR;
use windows_sys::w;

use super::settings_process::{SettingsEvent, SettingsProcess};
use events::{Event, EventSender};
use overlay::Overlay;
use shortcuts::RegisteredShortcuts;
use tray_menu::{MenuCommand, MenuContent, TrayMenu};

const MAIN_CLASS_NAME: PCWSTR = w!("DeadeyeMain");
const ICON_MESSAGE: u32 = WM_APP + 1;
/// A second start of the app sends it.
const OPEN_MESSAGE: u32 = WM_APP + 2;
/// The keyboard selected the tray icon. `windows-sys` lacks this Shell constant.
const NIN_KEYSELECT: u32 = WM_USER + 1;
const AUTOSAVE_TIMER: usize = 1;
const AUTOSAVE_DELAY_MILLISECONDS: u32 = 500;

/// Explorer sends it after a restart, which drops the tray icons.
static TASKBAR_CREATED_MESSAGE: OnceLock<u32> = OnceLock::new();

/// Runs until the user exits the app.
pub fn run() {
	if instance::open_running_instance() {
		return;
	}
	let (events, queue) = events::create_queue();
	let app = find_data_directory()
		.and_then(|data_directory| App::start(data_directory, events));
	match app {
		Some(app) => app.run(&queue),
		None => native_window::show_error(
			"Could not start Deadeye. Restart Windows and try again.",
		),
	}
}

struct App {
	window: HWND,
	controller: Controller<WindowsSystem>,
	settings_process: Option<SettingsProcess>,
	menu: Option<TrayMenu>,
	events: EventSender,
}

impl App {
	fn start(data_directory: PathBuf, events: EventSender) -> Option<Self> {
		// SAFETY: The message name is a valid string.
		TASKBAR_CREATED_MESSAGE
			.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) });
		// A message-only window would miss the restart of Explorer.
		let window = native_window::create_window(
			MAIN_CLASS_NAME,
			follow_message,
			WS_OVERLAPPED,
			0,
		)?;
		let system = WindowsSystem {
			overlay: Overlay::create()?,
			shortcuts: RegisteredShortcuts::new(window),
			events: events.clone(),
		};
		let mut controller = Controller::start(data_directory, system);
		controller.apply(Action::ShowCrosshair { is_shown: true });
		startup::follow_moved_executable();
		if !tray_icon::add_icon(window, ICON_MESSAGE) {
			// The icon appears when the taskbar starts.
			logging::write("could not add the tray icon", &[]);
		}
		let mut app =
			Self { window, controller, settings_process: None, menu: None, events };
		if app.controller.is_first_start() {
			app.open_settings();
		}
		Some(app)
	}

	fn run(mut self, queue: &Receiver<Event>) {
		let mut message = MSG::default();
		// SAFETY: The message outlives each call. The thread sleeps in `GetMessageW`.
		while unsafe { GetMessageW(&raw mut message, ptr::null_mut(), 0, 0) } > 0 {
			// SAFETY: `GetMessageW` filled the message.
			unsafe { DispatchMessageW(&raw const message) };
			while let Ok(event) = queue.try_recv() {
				if matches!(event, Event::ExitRequested) {
					self.controller.save_changes();
					tray_icon::remove_icon(self.window);
					return;
				}
				self.follow(event);
			}
		}
	}

	fn follow(&mut self, event: Event) {
		match event {
			Event::SettingsRequested => self.open_settings(),
			Event::MenuRequested(anchor) => {
				self.menu = TrayMenu::open(anchor, self.menu_content());
			},
			Event::Menu(event) => {
				let command = self.menu.as_mut().and_then(|menu| menu.follow(&event));
				if let Some(command) = command {
					self.run_command(command);
				}
			},
			Event::ShortcutPressed(identifier) => {
				match shortcuts::action_of(identifier) {
					Some(ShortcutAction::ShowOrHide) => {
						let is_shown = !self.controller.system().is_crosshair_shown();
						self.controller.apply(Action::ShowCrosshair { is_shown });
					},
					Some(ShortcutAction::NextProfile) => {
						self.controller.select_next_profile();
					},
					None => return,
				}
				self.show_change(None);
			},
			Event::MonitorsChanged => {
				self.controller.follow();
				self.show_change(None);
			},
			Event::AutosaveDue => {
				// SAFETY: The window belongs to this thread.
				unsafe { KillTimer(self.window, AUTOSAVE_TIMER) };
				self.controller.save_changes();
				self.show_change(None);
			},
			Event::Settings(SettingsEvent::Requested(request)) => {
				if let Some(process) = &mut self.settings_process {
					process.follow_request(request, &mut self.controller);
				}
				self.schedule_autosave();
			},
			Event::Settings(SettingsEvent::Closed) => {
				self.controller.save_changes();
				self.controller.apply(Action::PauseShortcuts { is_paused: false });
				if let Some(process) = self.settings_process.take()
					&& !process.finish()
				{
					report_settings_problem();
				}
			},
			Event::SessionEnding => self.controller.save_changes(),
			// The message loop ends before it gets here.
			Event::ExitRequested => {},
		}
	}

	fn run_command(&mut self, command: MenuCommand) {
		let action = match command {
			MenuCommand::ShowCrosshair(is_shown) => Action::ShowCrosshair { is_shown },
			MenuCommand::SelectProfile(name) => Action::SelectProfile { name },
			MenuCommand::StartWithWindows(is_on) => {
				Action::SetStartWithWindows { is_on }
			},
			MenuCommand::OpenSettings => {
				self.menu = None;
				return self.open_settings();
			},
			MenuCommand::Exit => Action::Exit,
			MenuCommand::Close => {
				self.menu = None;
				return;
			},
		};
		let reply = self.controller.apply(action);
		if let Some(Reply::Failed { message }) = &reply {
			logging::write(
				"a command of the tray menu failed",
				&[("message", message)],
			);
		}
		self.show_change(reply);
	}

	fn open_settings(&mut self) {
		if let Some(process) = &self.settings_process {
			allow_foreground(process);
			process.send(Notification::WindowRequested);
			return;
		}
		let events = self.events.clone();
		match SettingsProcess::start(move |event| events.send(Event::Settings(event))) {
			Ok(process) => {
				allow_foreground(&process);
				process.send_state(&self.controller, None);
				self.settings_process = Some(process);
			},
			Err(error) => {
				logging::write("could not start the settings", &[("error", &error)]);
				report_settings_problem();
			},
		}
	}

	/// Shows a change that the settings window did not request.
	fn show_change(&mut self, reply: Option<Reply>) {
		if let Some(process) = &self.settings_process {
			process.send_state(&self.controller, reply);
		}
		let content = self.menu_content();
		if let Some(menu) = &mut self.menu {
			menu.update(content);
		}
	}

	/// Each edit starts the delay again.
	fn schedule_autosave(&self) {
		if self.controller.has_unsaved_changes() {
			// SAFETY: The window belongs to this thread.
			unsafe {
				SetTimer(
					self.window,
					AUTOSAVE_TIMER,
					AUTOSAVE_DELAY_MILLISECONDS,
					None,
				);
			}
		}
	}

	fn menu_content(&self) -> MenuContent {
		let system = self.controller.system();
		MenuContent {
			is_crosshair_shown: system.is_crosshair_shown(),
			starts_with_windows: system.starts_with_windows(),
			profile_names: self.controller.profile_names().to_vec(),
			selected_profile: self.controller.settings().profile_name.clone(),
		}
	}
}

/// A message box waits for the user, so it must not run in the thread of the crosshair.
fn report_settings_problem() {
	thread::spawn(|| {
		native_window::show_error(
			"Could not show the settings. Update the graphics driver and try again.",
		);
	});
}

/// Only the foreground process can pass on the right to open a window in front.
fn allow_foreground(process: &SettingsProcess) {
	// SAFETY: The identifier is a plain value, and a stale one only fails.
	unsafe { AllowSetForegroundWindow(process.id()) };
}

struct WindowsSystem {
	overlay: Overlay,
	shortcuts: RegisteredShortcuts,
	events: EventSender,
}

impl System for WindowsSystem {
	fn follow(&mut self, settings: &Settings, crosshair: &Crosshair) {
		self.overlay.follow(settings, crosshair);
		self.shortcuts.follow(&settings.shortcuts);
	}

	fn show_crosshair(&mut self, is_shown: bool) {
		self.overlay.show(is_shown);
	}

	fn is_crosshair_shown(&self) -> bool {
		self.overlay.is_shown()
	}

	fn pause_shortcuts(&mut self, is_paused: bool) {
		self.shortcuts.pause(is_paused);
	}

	fn refused_shortcuts(&self) -> Vec<ShortcutAction> {
		self.shortcuts.refused().to_vec()
	}

	fn set_start_with_windows(&mut self, is_on: bool) -> Result<(), String> {
		startup::set_start_with_windows(is_on)
	}

	fn starts_with_windows(&self) -> bool {
		startup::starts_with_windows()
	}

	fn monitors(&self) -> Vec<Monitor> {
		monitors::list_monitors()
	}

	fn scale_factor(&self) -> f32 {
		self.overlay.scale_factor()
	}

	fn exit(&mut self) {
		self.events.send(Event::ExitRequested);
	}
}

unsafe extern "system" fn follow_message(
	window: HWND,
	message: u32,
	wparam: WPARAM,
	lparam: LPARAM,
) -> LRESULT {
	if TASKBAR_CREATED_MESSAGE.get() == Some(&message) {
		// The user still reaches the app by a second start if the icon is refused.
		tray_icon::add_icon(window, ICON_MESSAGE);
		return 0;
	}
	match message {
		ICON_MESSAGE => {
			match u32::from(low_word(lparam).cast_unsigned()) {
				NIN_SELECT | NIN_KEYSELECT => events::push(Event::SettingsRequested),
				WM_CONTEXTMENU => {
					let position = wparam.cast_signed();
					events::push(Event::MenuRequested(POINT {
						x: low_word(position).into(),
						y: high_word(position).into(),
					}));
				},
				_ => {},
			}
			0
		},
		OPEN_MESSAGE => {
			events::push(Event::SettingsRequested);
			0
		},
		WM_HOTKEY => {
			events::push(Event::ShortcutPressed(low_word(wparam.cast_signed()).into()));
			0
		},
		WM_TIMER => {
			events::push(Event::AutosaveDue);
			0
		},
		WM_QUERYENDSESSION => {
			events::push(Event::SessionEnding);
			1
		},
		// SAFETY: The arguments are those that Windows passed.
		_ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
	}
}

/// Coordinates are negative left of and above the primary monitor.
#[expect(
	clippy::cast_possible_truncation,
	reason = "The cast keeps the lowest 16 bits."
)]
fn low_word(value: isize) -> i16 {
	value as i16
}

fn high_word(value: isize) -> i16 {
	low_word(value >> 16)
}
