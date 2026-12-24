mod common;

use std::fs;

use common::TemporaryDirectory;
use deadeye::crosshair::{Bars, Color, Crosshair, Dot};
use deadeye::profiles::{
	ImportError, Profile, ProfileError, ProfileLibrary, export_profiles, parse_profiles,
};

fn green_crosshair() -> Crosshair {
	Crosshair {
		bars: Bars { color: Color::new(0x00, 0xFF, 0x7F), ..Bars::default() },
		..Crosshair::default()
	}
}

#[test]
fn a_new_library_holds_the_default_profile() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	assert_eq!(library.names(), ["Default"]);
	assert_eq!(library.load("Default"), Crosshair::default());
}

#[test]
fn profiles_survive_a_restart() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Sniper", &green_crosshair()).unwrap();

	let library = ProfileLibrary::in_data_directory(directory.path());
	assert_eq!(library.names(), ["Default", "Sniper"]);
	assert_eq!(library.load("Sniper"), green_crosshair());
}

#[test]
fn a_name_belongs_to_one_profile() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Sniper", &Crosshair::default()).unwrap();
	let result = library.create("SNIPER", &Crosshair::default());
	assert!(matches!(result, Err(ProfileError::NameTaken)));
	assert_eq!(library.find_unused_name("Sniper"), "Sniper 2");
}

#[test]
fn names_stay_inside_the_profile_directory() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	for name in ["", "../escape", "a/b", "a\\b", "con", "name.json", &"x".repeat(41)] {
		let result = library.create(name, &Crosshair::default());
		assert!(matches!(result, Err(ProfileError::InvalidName)), "{name:?}");
	}
}

#[test]
fn the_default_profile_stays() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	assert!(matches!(library.delete("Default"), Err(ProfileError::DefaultProfile)));
	let renamed = library.rename("default", "Other");
	assert!(matches!(renamed, Err(ProfileError::DefaultProfile)));
}

#[test]
fn an_invalid_field_gets_only_its_own_default() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Damaged", &green_crosshair()).unwrap();
	let path = directory.path().join("profiles/Damaged.json");
	let text = fs::read_to_string(&path).unwrap();
	let damaged = text
		.replace("\"length_px\": 6", "\"length_px\": \"long\"")
		.replace("\"gap_px\": 12", "\"gap_px\": 9000");
	assert_ne!(damaged, text);
	fs::write(&path, damaged).unwrap();

	let loaded = library.load("Damaged");
	assert_eq!(loaded.bars.color, Color::new(0x00, 0xFF, 0x7F));
	assert_eq!(loaded.bars.length_px, 6);
	assert_eq!(loaded.bars.gap_px, 50);
}

#[test]
fn an_unreadable_file_becomes_a_backup() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Broken", &green_crosshair()).unwrap();
	let path = directory.path().join("profiles/Broken.json");
	fs::write(&path, "not JSON").unwrap();

	assert_eq!(library.load("Broken"), Crosshair::default());
	let backup = directory.path().join("profiles/Broken.json.bak");
	assert_eq!(fs::read_to_string(backup).unwrap(), "not JSON");
}

#[test]
fn exported_profiles_import_unchanged() {
	let profiles = [
		Profile { name: "Sniper".to_owned(), crosshair: green_crosshair() },
		Profile { name: "Default".to_owned(), crosshair: Crosshair::default() },
	];
	let text = export_profiles(&profiles);
	assert_eq!(parse_profiles(&text, None).unwrap(), profiles);
}

#[test]
fn an_import_never_replaces_a_profile() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Sniper", &Crosshair::default()).unwrap();
	let imported = Profile { name: "Sniper".to_owned(), crosshair: green_crosshair() };

	let report = library.import(std::slice::from_ref(&imported)).unwrap();
	assert_eq!(report.imported, ["Sniper 2"]);
	assert_eq!(library.load("Sniper"), Crosshair::default());
	assert_eq!(library.load("Sniper 2"), green_crosshair());
}

#[test]
fn an_import_skips_a_profile_that_is_the_same() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Sniper", &green_crosshair()).unwrap();
	let same = Profile { name: "sniper".to_owned(), crosshair: green_crosshair() };

	let report = library.import(&[same]).unwrap();
	assert_eq!(report.unchanged, ["Sniper"]);
	assert_eq!(library.names(), ["Default", "Sniper"]);
}

#[test]
fn a_profile_file_imports_under_its_file_name() {
	let text = r##"{ "version": 1, "dot": { "color": "#FF0000", "size_px": 99 } }"##;
	let profiles = parse_profiles(text, Some("Red dot")).unwrap();
	let dot =
		Dot { color: Color::new(0xFF, 0x00, 0x00), size_px: 30, ..Dot::default() };
	let expected = Profile {
		name: "Red dot".to_owned(),
		crosshair: Crosshair { dot, ..Crosshair::default() },
	};
	assert_eq!(profiles, [expected]);
}

#[test]
fn other_text_is_not_a_profile() {
	for text in ["", "hello", "[]", r#"{"version": 1}"#, r#"{"name": "package"}"#] {
		assert_eq!(parse_profiles(text, None), Err(ImportError::NotProfiles), "{text}");
	}
	let newer = r#"{"format": "deadeye-profiles", "version": 99, "profiles": []}"#;
	assert_eq!(parse_profiles(newer, None), Err(ImportError::Newer));
}

#[test]
fn a_profile_of_version_1_has_straight_bars() {
	let directory = TemporaryDirectory::new();
	let library = ProfileLibrary::in_data_directory(directory.path());
	library.create("Sniper", &green_crosshair()).unwrap();
	let path = directory.path().join("profiles/Sniper.json");
	let text = fs::read_to_string(&path).unwrap();
	assert!(text.contains(r#""version": 2"#) && text.contains("is_angled"));
	let old: String = text
		.replace(r#""version": 2"#, r#""version": 1"#)
		.lines()
		.filter(|line| !line.contains("is_angled"))
		.collect();
	fs::write(&path, old).unwrap();
	assert_eq!(library.load("Sniper"), green_crosshair());
}
