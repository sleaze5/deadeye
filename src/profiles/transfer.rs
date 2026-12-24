use std::fmt;

use serde::Serialize;
use serde_json::{Map, Value};

use super::library::IMPORTED_NAME;
use super::{MIGRATIONS, PROFILE_VERSION, Profile};
use crate::crosshair::Crosshair;
use crate::metadata;
use crate::storage::{MigrationError, migrate};

const EXPORT_FORMAT: &str = "deadeye-profiles";
const EXPORT_VERSION: u32 = 1;

#[derive(Serialize)]
struct Export<'a> {
	format: &'static str,
	version: u32,
	app_version: &'static str,
	profiles: Vec<ExportedProfile<'a>>,
}

#[derive(Serialize)]
struct ExportedProfile<'a> {
	name: &'a str,
	version: u32,
	#[serde(flatten)]
	crosshair: &'a Crosshair,
}

pub fn export_profiles(profiles: &[Profile]) -> String {
	let export = Export {
		format: EXPORT_FORMAT,
		version: EXPORT_VERSION,
		app_version: metadata::VERSION,
		profiles: profiles
			.iter()
			.map(|profile| ExportedProfile {
				name: &profile.name,
				version: PROFILE_VERSION,
				crosshair: &profile.crosshair,
			})
			.collect(),
	};
	// A profile holds only strings, numbers, and booleans, which always serialize.
	serde_json::to_string_pretty(&export).unwrap_or_default()
}

/// Takes an export, or one profile file, which has the name of its file.
pub fn parse_profiles(
	text: &str,
	file_name: Option<&str>,
) -> Result<Vec<Profile>, ImportError> {
	let Ok(Value::Object(mut document)) = serde_json::from_str(text) else {
		return Err(ImportError::NotProfiles);
	};
	if document.get("format").and_then(Value::as_str) != Some(EXPORT_FORMAT) {
		let crosshair = read_crosshair(document)?;
		let name = file_name.unwrap_or(IMPORTED_NAME).to_owned();
		return Ok(vec![Profile { name, crosshair }]);
	}
	let version = document.get("version").and_then(Value::as_u64);
	if version.is_none_or(|version| version > u64::from(EXPORT_VERSION)) {
		return Err(ImportError::Newer);
	}
	let Some(Value::Array(entries)) = document.remove("profiles") else {
		return Err(ImportError::NotProfiles);
	};
	let mut profiles = Vec::new();
	for entry in entries {
		let Value::Object(mut entry) = entry else {
			continue;
		};
		let name = match entry.remove("name") {
			Some(Value::String(name)) => name,
			_ => IMPORTED_NAME.to_owned(),
		};
		match read_crosshair(entry) {
			Ok(crosshair) => profiles.push(Profile { name, crosshair }),
			Err(ImportError::Newer) => return Err(ImportError::Newer),
			// An unreadable profile is left out.
			Err(ImportError::NotProfiles) => {},
		}
	}
	if profiles.is_empty() {
		return Err(ImportError::NotProfiles);
	}
	Ok(profiles)
}

fn read_crosshair(document: Map<String, Value>) -> Result<Crosshair, ImportError> {
	// A field that is missing gets its default, so another JSON file would also parse.
	if !document.contains_key("bars") && !document.contains_key("dot") {
		return Err(ImportError::NotProfiles);
	}
	migrate::<Crosshair>(document, PROFILE_VERSION, &MIGRATIONS)
		.map(Crosshair::clamped)
		.map_err(ImportError::from)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportError {
	NotProfiles,
	Newer,
}

impl fmt::Display for ImportError {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		formatter.write_str(match self {
			Self::NotProfiles => {
				"The text holds no profiles of this app. Use a file or text that the app exported."
			},
			Self::Newer => {
				"A newer version of the app exported these profiles. Update the app."
			},
		})
	}
}

impl std::error::Error for ImportError {}

impl From<MigrationError> for ImportError {
	fn from(error: MigrationError) -> Self {
		match error {
			MigrationError::Invalid => Self::NotProfiles,
			MigrationError::Newer => Self::Newer,
		}
	}
}
