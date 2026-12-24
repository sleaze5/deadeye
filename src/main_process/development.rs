use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use deadeye::controller::{Controller, System};
use deadeye::crosshair::Crosshair;
use deadeye::find_data_directory;
use deadeye::messages::Monitor;
use deadeye::settings::{Settings, ShortcutAction};

use super::settings_process::{SettingsEvent, SettingsProcess};

const AUTOSAVE_DELAY: Duration = Duration::from_millis(500);

/// Opens the settings window without a crosshair, a tray icon, or shortcuts, which
/// exist only on Windows.
pub fn run() {
	let directory = find_data_directory().expect("HOME is set");
	let mut controller = Controller::start(directory, SimulatedSystem::default());
	let (sender, events) = mpsc::channel();
	let mut window = SettingsProcess::start(move |event| {
		// The process ends with its receiver.
		let _ = sender.send(event);
	})
	.expect("the settings window starts");
	window.send_state(&controller, None);
	while !controller.system().is_exiting {
		match events.recv_timeout(AUTOSAVE_DELAY) {
			Ok(SettingsEvent::Requested(request)) => {
				window.follow_request(request, &mut controller);
			},
			Err(RecvTimeoutError::Timeout) if controller.has_unsaved_changes() => {
				controller.save_changes();
				window.send_state(&controller, None);
			},
			Err(RecvTimeoutError::Timeout) => {},
			Ok(SettingsEvent::Closed) | Err(RecvTimeoutError::Disconnected) => break,
		}
	}
	controller.save_changes();
	window.finish();
}

#[derive(Default)]
struct SimulatedSystem {
	is_hidden: bool,
	starts_with_windows: bool,
	is_exiting: bool,
}

impl System for SimulatedSystem {
	fn follow(&mut self, _settings: &Settings, _crosshair: &Crosshair) {}

	fn show_crosshair(&mut self, is_shown: bool) {
		self.is_hidden = !is_shown;
	}

	fn is_crosshair_shown(&self) -> bool {
		!self.is_hidden
	}

	fn pause_shortcuts(&mut self, _is_paused: bool) {}

	fn refused_shortcuts(&self) -> Vec<ShortcutAction> {
		Vec::new()
	}

	fn set_start_with_windows(&mut self, is_on: bool) -> Result<(), String> {
		self.starts_with_windows = is_on;
		Ok(())
	}

	fn starts_with_windows(&self) -> bool {
		self.starts_with_windows
	}

	fn monitors(&self) -> Vec<Monitor> {
		[(1, 2560, 1440), (2, 1920, 1080)]
			.map(|(number, width_px, height_px)| Monitor {
				device_name: format!(r"\\.\DISPLAY{number}"),
				display_name: format!("Monitor {number}"),
				width_px,
				height_px,
				is_primary: number == 1,
			})
			.to_vec()
	}

	fn scale_factor(&self) -> f32 {
		1.0
	}

	fn exit(&mut self) {
		self.is_exiting = true;
	}
}
