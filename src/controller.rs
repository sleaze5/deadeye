use std::path::PathBuf;

use crate::crosshair::Crosshair;
use crate::messages::{Action, ExportScope, ImportSource, Monitor, Reply, State};
use crate::profiles::{
	DEFAULT_PROFILE_NAME, ImportReport, Profile, ProfileError, ProfileLibrary,
	export_profiles, parse_profiles,
};
use crate::settings::{Settings, ShortcutAction};
use crate::{logging, old_config};

const CREATED_PROFILE_NAME: &str = "New profile";

/// The parts of the app that belong to the operating system.
pub trait System {
	/// Shows the crosshair and registers the shortcuts as the arguments say. Costs
	/// nothing when neither changed.
	fn follow(&mut self, settings: &Settings, crosshair: &Crosshair);
	fn show_crosshair(&mut self, is_shown: bool);
	fn is_crosshair_shown(&self) -> bool;
	fn pause_shortcuts(&mut self, is_paused: bool);
	fn refused_shortcuts(&self) -> Vec<ShortcutAction>;
	fn set_start_with_windows(&mut self, is_on: bool) -> Result<(), String>;
	fn starts_with_windows(&self) -> bool;
	fn monitors(&self) -> Vec<Monitor>;
	fn scale_factor(&self) -> f32;
	/// Ends both processes after the current action.
	fn exit(&mut self);
}

/// The only owner of the settings and the profiles.
pub struct Controller<S> {
	data_directory: PathBuf,
	library: ProfileLibrary,
	settings: Settings,
	profiles: Vec<Profile>,
	crosshair: Crosshair,
	has_unsaved_changes: bool,
	save_problem: Option<String>,
	is_first_start: bool,
	system: S,
}

impl<S: System> Controller<S> {
	pub fn start(data_directory: PathBuf, system: S) -> Self {
		let library = ProfileLibrary::in_data_directory(&data_directory);
		old_config::import(&data_directory, &library);
		let is_first_start = !Settings::is_saved(&data_directory);
		let mut settings = Settings::load(&data_directory);
		settings.profile_name = library
			.find(&settings.profile_name)
			.unwrap_or_else(|| DEFAULT_PROFILE_NAME.to_owned());
		let mut controller = Self {
			crosshair: library.load(&settings.profile_name),
			profiles: library.read_all(),
			data_directory,
			library,
			settings,
			has_unsaved_changes: false,
			save_problem: None,
			is_first_start,
			system,
		};
		if is_first_start {
			controller.edit_settings(|_| {});
		}
		controller.follow();
		controller
	}

	pub fn apply(&mut self, action: Action) -> Option<Reply> {
		let outcome = match action {
			Action::EditCrosshair { profile_name, crosshair } => {
				if profile_name == self.settings.profile_name {
					self.edit_crosshair(crosshair);
				}
				Ok(None)
			},
			Action::SelectProfile { name } => {
				self.select_profile(&name);
				Ok(None)
			},
			Action::CreateProfile => {
				self.add_profile(CREATED_PROFILE_NAME, Crosshair::default())
			},
			Action::DuplicateProfile => {
				let name = self.settings.profile_name.clone();
				self.add_profile(&name, self.crosshair)
			},
			Action::RenameProfile { name } => self.rename_profile(&name),
			Action::DeleteProfile => self.delete_profile(),
			Action::ImportProfiles { sources } => self.import_profiles(&sources),
			Action::ExportProfiles { scope } => {
				Ok(Some(Reply::Exported { text: self.export_profiles(scope) }))
			},
			Action::SelectMonitor { device_name } => {
				self.edit_settings(|settings| settings.monitor = device_name);
				Ok(None)
			},
			Action::SetWindowsScaling { is_on } => {
				self.edit_settings(|settings| settings.follows_windows_scaling = is_on);
				Ok(None)
			},
			Action::SetPreviewBackground { background } => {
				self.edit_settings(|settings| settings.preview_background = background);
				Ok(None)
			},
			Action::SetShortcut { action, shortcut } => {
				self.edit_settings(|settings| settings.shortcuts.set(action, shortcut));
				Ok(None)
			},
			Action::PauseShortcuts { is_paused } => {
				self.system.pause_shortcuts(is_paused);
				Ok(None)
			},
			Action::ShowCrosshair { is_shown } => {
				self.system.show_crosshair(is_shown);
				Ok(None)
			},
			Action::SetStartWithWindows { is_on } => {
				self.system.set_start_with_windows(is_on).map(|()| None)
			},
			Action::Exit => {
				self.system.exit();
				Ok(None)
			},
		};
		outcome.unwrap_or_else(|message| Some(Reply::Failed { message }))
	}

	pub fn state(&self, last_request: u64) -> State {
		let monitors = self.system.monitors();
		let is_monitor_connected = self.settings.monitor.as_ref().is_none_or(|name| {
			monitors.iter().any(|monitor| monitor.device_name == *name)
		});
		State {
			last_request,
			settings: self.settings.clone(),
			profiles: self.profiles.clone(),
			crosshair: self.crosshair,
			has_unsaved_changes: self.has_unsaved_changes,
			save_problem: self.save_problem.clone(),
			is_crosshair_shown: self.system.is_crosshair_shown(),
			starts_with_windows: self.system.starts_with_windows(),
			monitors,
			is_monitor_connected,
			scale_factor: self.system.scale_factor(),
			refused_shortcuts: self.system.refused_shortcuts(),
		}
	}

	pub fn system(&self) -> &S {
		&self.system
	}

	/// Whether this computer had no settings of the app before.
	pub fn is_first_start(&self) -> bool {
		self.is_first_start
	}

	pub fn settings(&self) -> &Settings {
		&self.settings
	}

	pub fn profiles(&self) -> &[Profile] {
		&self.profiles
	}

	/// An edit waits for [`Self::save_changes`], so that a drag does not write a file
	/// for each step.
	pub fn has_unsaved_changes(&self) -> bool {
		self.has_unsaved_changes
	}

	pub fn save_changes(&mut self) {
		if !self.has_unsaved_changes {
			return;
		}
		self.has_unsaved_changes = false;
		let name = &self.settings.profile_name;
		self.save_problem = self.library.save(name, &self.crosshair).err().map(|error| {
			logging::write("could not save the profile", &[("error", &error)]);
			format!("Could not save {name}. Check the free space of the disk, then change the profile again.")
		});
	}

	/// Applies a change of the monitors.
	pub fn follow(&mut self) {
		self.system.follow(&self.settings, &self.crosshair);
	}

	pub fn select_next_profile(&mut self) {
		let current = self
			.profiles
			.iter()
			.position(|profile| profile.name == self.settings.profile_name)
			.unwrap_or_default();
		let next = (current + 1) % self.profiles.len();
		self.select_profile(&self.profiles[next].name.clone());
	}

	fn select_profile(&mut self, name: &str) {
		let Some(name) = self.library.find(name) else {
			self.profiles = self.library.read_all();
			return;
		};
		self.save_changes();
		let profile_problem = self.save_problem.take();
		self.crosshair = self.library.load(&name);
		self.profiles = self.library.read_all();
		self.edit_settings(|settings| settings.profile_name = name);
		self.save_problem = self.save_problem.take().or(profile_problem);
	}

	fn edit_crosshair(&mut self, crosshair: Crosshair) {
		self.crosshair = crosshair.clamped();
		self.has_unsaved_changes = true;
		let selected = self
			.profiles
			.iter_mut()
			.find(|profile| profile.name == self.settings.profile_name);
		if let Some(profile) = selected {
			profile.crosshair = self.crosshair;
		}
		self.follow();
	}

	fn edit_settings(&mut self, edit: impl FnOnce(&mut Settings)) {
		edit(&mut self.settings);
		self.save_problem = self.settings.save(&self.data_directory).err().map(|error| {
			logging::write("could not save the settings", &[("error", &error)]);
			"Could not save the settings. Check the free space of the disk, then change the setting again."
				.to_owned()
		});
		self.follow();
	}

	fn add_profile(
		&mut self,
		base_name: &str,
		crosshair: Crosshair,
	) -> Result<Option<Reply>, String> {
		let name = self
			.library
			.create(&self.library.find_unused_name(base_name), &crosshair)
			.map_err(describe)?;
		self.select_profile(&name);
		Ok(None)
	}

	fn rename_profile(&mut self, name: &str) -> Result<Option<Reply>, String> {
		self.save_changes();
		let current = &self.settings.profile_name;
		let name = self.library.rename(current, name).map_err(describe)?;
		self.select_profile(&name);
		Ok(None)
	}

	fn delete_profile(&mut self) -> Result<Option<Reply>, String> {
		self.library.delete(&self.settings.profile_name).map_err(describe)?;
		self.has_unsaved_changes = false;
		self.select_profile(DEFAULT_PROFILE_NAME);
		Ok(None)
	}

	fn import_profiles(
		&mut self,
		sources: &[ImportSource],
	) -> Result<Option<Reply>, String> {
		self.save_changes();
		let mut profiles = Vec::new();
		for source in sources {
			let parsed = parse_profiles(&source.text, source.file_name.as_deref());
			profiles.extend(parsed.map_err(|error| match &source.file_name {
				Some(name) => format!("{name}: {error}"),
				None => error.to_string(),
			})?);
		}
		let report: ImportReport = self.library.import(&profiles).map_err(describe)?;
		match report.imported.as_slice() {
			[name] => self.select_profile(name),
			_ => self.profiles = self.library.read_all(),
		}
		Ok(Some(Reply::Imported { report }))
	}

	fn export_profiles(&mut self, scope: ExportScope) -> String {
		self.save_changes();
		match scope {
			ExportScope::Current => export_profiles(&[Profile {
				name: self.settings.profile_name.clone(),
				crosshair: self.crosshair,
			}]),
			ExportScope::All => export_profiles(&self.library.read_all()),
		}
	}
}

#[expect(clippy::needless_pass_by_value, reason = "It fits the closure of map_err.")]
fn describe(error: ProfileError) -> String {
	if let ProfileError::File(cause) = &error {
		logging::write("could not change the profile file", &[("error", cause)]);
	}
	error.to_string()
}
