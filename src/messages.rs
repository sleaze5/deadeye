use std::io::{self, BufRead, Write};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::crosshair::Crosshair;
use crate::profiles::{ImportReport, Profile};
use crate::settings::{PreviewBackground, Settings, ShortcutAction};
use crate::shortcut::Shortcut;

/// The settings process sends it to the main process.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
	/// Counts from 1, so that a [`State`] can say which requests it already includes.
	pub number: u64,
	pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Action {
	EditCrosshair {
		/// The profile can change from the tray while the user edits it.
		profile_name: String,
		crosshair: Crosshair,
	},
	SelectProfile {
		name: String,
	},
	CreateProfile,
	DuplicateProfile,
	RenameProfile {
		name: String,
	},
	DeleteProfile,
	ImportProfiles {
		sources: Vec<ImportSource>,
	},
	ExportProfiles {
		scope: ExportScope,
	},
	SelectMonitor {
		device_name: Option<String>,
	},
	SetWindowsScaling {
		is_on: bool,
	},
	SetPreviewBackground {
		background: PreviewBackground,
	},
	SetShortcut {
		action: ShortcutAction,
		shortcut: Option<Shortcut>,
	},
	/// Windows gives a registered key combination to its owner only, so the window
	/// cannot record it again before the pause.
	PauseShortcuts {
		is_paused: bool,
	},
	ShowCrosshair {
		is_shown: bool,
	},
	SetStartWithWindows {
		is_on: bool,
	},
	Exit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportSource {
	pub text: String,
	pub file_name: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportScope {
	Current,
	All,
}

/// The main process sends it to the settings process.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Notification {
	StateChanged { state: Box<State>, reply: Option<Reply> },
	WindowRequested,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[expect(
	clippy::struct_excessive_bools,
	reason = "Each switch of the window is on or off, apart from the others."
)]
pub struct State {
	pub last_request: u64,
	pub settings: Settings,
	pub profiles: Vec<Profile>,
	pub crosshair: Crosshair,
	pub has_unsaved_changes: bool,
	pub save_problem: Option<String>,
	pub is_crosshair_shown: bool,
	pub starts_with_windows: bool,
	pub monitors: Vec<Monitor>,
	pub is_monitor_connected: bool,
	pub scale_factor: f32,
	/// The shortcuts that another app already uses.
	pub refused_shortcuts: Vec<ShortcutAction>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Monitor {
	pub device_name: String,
	pub display_name: String,
	pub width_px: i32,
	pub height_px: i32,
	pub is_primary: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reply {
	Failed { message: String },
	Exported { text: String },
	Imported { report: ImportReport },
}

/// Writes one line, which [`read_messages`] reads on the other side of the pipe.
pub fn write_message(
	mut writer: impl Write,
	message: &impl Serialize,
) -> io::Result<()> {
	let mut line = serde_json::to_string(message)?;
	line.push('\n');
	writer.write_all(line.as_bytes())?;
	writer.flush()
}

/// Ends when the other process closes the pipe. Skips a line that is not a message.
pub fn read_messages<T: DeserializeOwned>(
	reader: impl BufRead,
) -> impl Iterator<Item = T> {
	reader
		.lines()
		.map_while(Result::ok)
		.filter_map(|line| serde_json::from_str(&line).ok())
}
