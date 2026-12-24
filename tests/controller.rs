mod common;

use std::fs;
use std::path::Path;

use common::TemporaryDirectory;
use deadeye::controller::{Controller, System};
use deadeye::crosshair::{Bars, Color, Crosshair, Dot, Shape};
use deadeye::messages::{Action, ExportScope, ImportSource, Monitor, Reply};
use deadeye::settings::{Settings, ShortcutAction};

#[derive(Default)]
struct FakeSystem {
	displayed: Crosshair,
	is_hidden: bool,
	starts_with_windows: bool,
}

impl System for FakeSystem {
	fn follow(&mut self, _settings: &Settings, crosshair: &Crosshair) {
		self.displayed = *crosshair;
	}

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
		vec![Monitor {
			device_name: r"\\.\DISPLAY1".to_owned(),
			display_name: "Monitor 1".to_owned(),
			width_px: 1920,
			height_px: 1080,
			is_primary: true,
		}]
	}

	fn scale_factor(&self) -> f32 {
		1.0
	}

	fn exit(&mut self) {}
}

fn start(directory: &Path) -> Controller<FakeSystem> {
	Controller::start(directory.to_owned(), FakeSystem::default())
}

fn crosshair_with_gap(gap_px: i32) -> Crosshair {
	Crosshair { bars: Bars { gap_px, ..Bars::default() }, ..Crosshair::default() }
}

fn edit(controller: &mut Controller<FakeSystem>, crosshair: Crosshair) {
	let profile_name = controller.settings().profile_name.clone();
	let reply = controller.apply(Action::EditCrosshair { profile_name, crosshair });
	assert_eq!(reply, None);
}

fn select(controller: &mut Controller<FakeSystem>, name: &str) {
	controller.apply(Action::SelectProfile { name: name.to_owned() });
}

fn profile_names(controller: &Controller<FakeSystem>) -> Vec<&str> {
	controller.profiles().iter().map(|profile| profile.name.as_str()).collect()
}

#[test]
fn an_edit_shows_at_once_and_survives_a_restart() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	edit(&mut controller, crosshair_with_gap(20));
	assert_eq!(controller.system().displayed, crosshair_with_gap(20));
	assert!(controller.has_unsaved_changes());
	controller.save_changes();
	assert!(!controller.has_unsaved_changes());
	assert_eq!(start(directory.path()).system().displayed, crosshair_with_gap(20));
}

#[test]
fn a_switch_of_the_profile_saves_the_edit() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	controller.apply(Action::CreateProfile);
	assert_eq!(controller.settings().profile_name, "New profile");
	edit(&mut controller, crosshair_with_gap(20));
	select(&mut controller, "Default");
	assert_eq!(controller.system().displayed, Crosshair::default());
	select(&mut controller, "New profile");
	assert_eq!(controller.system().displayed, crosshair_with_gap(20));
}

#[test]
fn a_late_edit_never_changes_another_profile() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	controller.apply(Action::CreateProfile);
	controller.apply(Action::EditCrosshair {
		profile_name: "Default".to_owned(),
		crosshair: crosshair_with_gap(20),
	});
	assert_eq!(controller.system().displayed, Crosshair::default());
	assert!(!controller.has_unsaved_changes());
}

#[test]
fn a_duplicate_starts_as_the_selected_profile() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	edit(&mut controller, crosshair_with_gap(20));
	controller.apply(Action::DuplicateProfile);
	assert_eq!(controller.settings().profile_name, "Default 2");
	assert_eq!(controller.system().displayed, crosshair_with_gap(20));
}

#[test]
fn a_rename_keeps_the_crosshair() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	controller.apply(Action::CreateProfile);
	edit(&mut controller, crosshair_with_gap(20));
	controller.apply(Action::RenameProfile { name: "Sniper".to_owned() });
	assert_eq!(profile_names(&controller), ["Default", "Sniper"]);
	assert_eq!(controller.settings().profile_name, "Sniper");
	assert_eq!(controller.system().displayed, crosshair_with_gap(20));
}

#[test]
fn a_failed_action_says_why() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	let reply = controller.apply(Action::DeleteProfile);
	let expected = "The default profile keeps its name and cannot be deleted.";
	assert_eq!(reply, Some(Reply::Failed { message: expected.to_owned() }));
}

#[test]
fn a_deleted_profile_gives_way_to_the_default() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	controller.apply(Action::CreateProfile);
	edit(&mut controller, crosshair_with_gap(20));
	controller.apply(Action::DeleteProfile);
	assert_eq!(profile_names(&controller), ["Default"]);
	assert_eq!(controller.system().displayed, Crosshair::default());
}

#[test]
fn the_next_profile_goes_around() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	controller.apply(Action::CreateProfile);
	select(&mut controller, "Default");
	controller.select_next_profile();
	assert_eq!(controller.settings().profile_name, "New profile");
	controller.select_next_profile();
	assert_eq!(controller.settings().profile_name, "Default");
}

#[test]
fn an_export_brings_the_profiles_to_another_computer() {
	let (first, second) = (TemporaryDirectory::new(), TemporaryDirectory::new());
	let mut controller = start(first.path());
	controller.apply(Action::CreateProfile);
	edit(&mut controller, crosshair_with_gap(20));
	let reply =
		controller.apply(Action::ExportProfiles { scope: ExportScope::Current });
	let Some(Reply::Exported { text }) = reply else {
		panic!("expected an export, found {reply:?}");
	};

	let mut controller = start(second.path());
	let sources = vec![ImportSource { text, file_name: None }];
	let reply = controller.apply(Action::ImportProfiles { sources });
	assert!(matches!(reply, Some(Reply::Imported { .. })));
	assert_eq!(controller.settings().profile_name, "New profile");
	assert_eq!(controller.system().displayed, crosshair_with_gap(20));
}

#[test]
fn a_disconnected_monitor_stays_selected() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	let device_name = Some(r"\\.\DISPLAY7".to_owned());
	controller.apply(Action::SelectMonitor { device_name: device_name.clone() });
	let state = start(directory.path()).state(0);
	assert_eq!(state.settings.monitor, device_name);
	assert!(!state.is_monitor_connected);
}

#[test]
fn the_config_of_version_1_0_0_moves_to_the_new_files() {
	let directory = TemporaryDirectory::new();
	let old_config = r##"{
		"version": 1,
		"active": "Sniper",
		"windows_scaling": false,
		"default": { "bars": { "gap": 3 }, "dot": { "enabled": false } },
		"profiles": [ { "name": "Sniper", "crosshair": {
			"bars": {
				"top": false, "bottom": true, "left": true, "right": true,
				"color": "#00FF7F", "length": 9, "thickness": 3, "gap": 20,
				"shape": "Sharp", "opacity": 0.75,
				"outline": { "enabled": false, "color": "#112233", "thickness": 4, "opacity": 0.5 }
			},
			"dot": { "enabled": true, "color": "#FF0000", "size": 5 }
		} } ]
	}"##;
	let path = directory.path().join("config.json");
	fs::write(&path, old_config).unwrap();

	let mut controller = start(directory.path());
	assert_eq!(profile_names(&controller), ["Default", "Sniper"]);
	assert_eq!(controller.settings().profile_name, "Sniper");
	assert!(!controller.settings().follows_windows_scaling);
	let Crosshair { bars, dot, .. } = controller.system().displayed;
	assert!(!bars.has_top && bars.has_bottom && bars.has_left && bars.has_right);
	assert_eq!(bars.color, Color::new(0x00, 0xFF, 0x7F));
	assert_eq!((bars.length_px, bars.thickness_px, bars.gap_px), (9, 3, 20));
	assert_eq!((bars.shape, bars.opacity_percent), (Shape::Sharp, 75));
	assert!(!bars.outline.is_shown);
	assert_eq!(bars.outline.color, Color::new(0x11, 0x22, 0x33));
	assert_eq!((bars.outline.thickness_px, bars.outline.opacity_percent), (4, 50));
	assert_eq!((dot.color, dot.size_px), (Color::new(0xFF, 0x00, 0x00), 5));

	select(&mut controller, "Default");
	assert_eq!(controller.system().displayed.bars.gap_px, 3);
	assert_eq!(
		controller.system().displayed.dot,
		Dot { is_shown: false, ..Dot::default() }
	);
	assert!(!path.exists());
	let backup = fs::read_to_string(directory.path().join("config.json.bak")).unwrap();
	assert_eq!(backup, old_config);
}

#[test]
fn only_the_first_start_is_the_first() {
	let directory = TemporaryDirectory::new();
	assert!(start(directory.path()).is_first_start());
	assert!(!start(directory.path()).is_first_start());
}

#[test]
fn an_update_from_version_1_0_0_is_not_the_first_start() {
	let directory = TemporaryDirectory::new();
	fs::write(directory.path().join("config.json"), "{}").unwrap();
	assert!(!start(directory.path()).is_first_start());
}

#[test]
fn a_profile_that_could_not_be_saved_is_still_reported_after_a_switch() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	controller.apply(Action::CreateProfile);
	edit(&mut controller, crosshair_with_gap(20));
	let temporary_file = directory.path().join("profiles/New profile.json.tmp");
	fs::create_dir(temporary_file).unwrap();
	select(&mut controller, "Default");
	assert_eq!(
		controller.state(0).save_problem.as_deref(),
		Some(
			"Could not save New profile. Check the free space of the disk, then change the profile again."
		)
	);
}

#[test]
fn the_profiles_have_the_newest_edit() {
	let directory = TemporaryDirectory::new();
	let mut controller = start(directory.path());
	edit(&mut controller, crosshair_with_gap(20));
	assert_eq!(controller.profiles()[0].crosshair, crosshair_with_gap(20));
}

#[test]
fn a_start_leaves_the_files_of_other_profiles_alone() {
	let directory = TemporaryDirectory::new();
	let file = directory.path().join("profiles/Broken.json");
	fs::create_dir(directory.path().join("profiles")).unwrap();
	fs::write(&file, "{").unwrap();
	let controller = start(directory.path());
	assert_eq!(profile_names(&controller), ["Broken", "Default"]);
	assert!(file.exists());
}
