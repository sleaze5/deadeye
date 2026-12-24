#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod main_process;
mod platform;
mod settings_window;

use std::process::ExitCode;

/// The main process starts itself with this argument to open the settings window.
const SETTINGS_ARGUMENT: &str = "--settings";

fn main() -> ExitCode {
	deadeye::logging::log_panics();
	if std::env::args().nth(1).as_deref() == Some(SETTINGS_ARGUMENT) {
		settings_window::run()
	} else {
		main_process::run();
		ExitCode::SUCCESS
	}
}
