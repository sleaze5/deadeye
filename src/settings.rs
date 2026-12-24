use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::profiles::DEFAULT_PROFILE_NAME;
use crate::shortcut::Shortcut;
use crate::storage::{Migration, VersionedFile};

const FILE_STEM: &str = "settings";
const SETTINGS_VERSION: u32 = 1;
const MIGRATIONS: [Migration; SETTINGS_VERSION as usize - 1] = [];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
	pub profile_name: String,
	/// The device name of the monitor in Windows. `None` is the primary monitor.
	pub monitor: Option<String>,
	pub follows_windows_scaling: bool,
	pub shortcuts: Shortcuts,
	pub preview_background: PreviewBackground,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortcuts {
	pub show_or_hide: Option<Shortcut>,
	pub next_profile: Option<Shortcut>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutAction {
	ShowOrHide,
	NextProfile,
}

impl ShortcutAction {
	pub const ALL: [Self; 2] = [Self::ShowOrHide, Self::NextProfile];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PreviewBackground {
	#[default]
	Dark,
	Light,
	Sky,
	Sand,
	Grass,
}

impl Default for Settings {
	fn default() -> Self {
		Self {
			profile_name: DEFAULT_PROFILE_NAME.to_owned(),
			monitor: None,
			follows_windows_scaling: true,
			shortcuts: Shortcuts::default(),
			preview_background: PreviewBackground::default(),
		}
	}
}

impl Shortcuts {
	pub fn get(&self, action: ShortcutAction) -> Option<&Shortcut> {
		match action {
			ShortcutAction::ShowOrHide => self.show_or_hide.as_ref(),
			ShortcutAction::NextProfile => self.next_profile.as_ref(),
		}
	}

	/// One key combination runs one action, so the other action loses it.
	pub fn set(&mut self, action: ShortcutAction, shortcut: Option<Shortcut>) {
		if shortcut.is_some() {
			for other in ShortcutAction::ALL {
				if self.get(other) == shortcut.as_ref() {
					*self.slot(other) = None;
				}
			}
		}
		*self.slot(action) = shortcut;
	}

	fn slot(&mut self, action: ShortcutAction) -> &mut Option<Shortcut> {
		match action {
			ShortcutAction::ShowOrHide => &mut self.show_or_hide,
			ShortcutAction::NextProfile => &mut self.next_profile,
		}
	}
}

impl Settings {
	pub(crate) fn load(directory: &Path) -> Self {
		settings_file(directory).load()
	}

	pub(crate) fn is_saved(directory: &Path) -> bool {
		settings_file(directory).exists()
	}

	pub(crate) fn save(&self, directory: &Path) -> io::Result<()> {
		settings_file(directory).save(self)
	}
}

fn settings_file(directory: &Path) -> VersionedFile {
	VersionedFile {
		directory: directory.to_owned(),
		file_stem: FILE_STEM.to_owned(),
		version: SETTINGS_VERSION,
		migrations: &MIGRATIONS,
	}
}
