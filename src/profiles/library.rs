use std::path::{Path, PathBuf};
use std::{fmt, fs, io};

use serde::{Deserialize, Serialize};

use super::{MIGRATIONS, PROFILE_VERSION, Profile};
use crate::crosshair::Crosshair;
use crate::storage::VersionedFile;

pub const DEFAULT_PROFILE_NAME: &str = "Default";
const DIRECTORY_NAME: &str = "profiles";
const EXTENSION: &str = "json";
const MAX_NAME_LENGTH: usize = 40;
pub(super) const IMPORTED_NAME: &str = "Imported profile";
/// Windows reserves these device names, also with an extension.
const RESERVED_NAMES: [&str; 22] = [
	"con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7",
	"com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8",
	"lpt9",
];

pub struct ProfileLibrary {
	directory: PathBuf,
}

impl ProfileLibrary {
	pub fn in_data_directory(data_directory: &Path) -> Self {
		Self { directory: data_directory.join(DIRECTORY_NAME) }
	}

	pub fn names(&self) -> Vec<String> {
		let mut names: Vec<String> = fs::read_dir(&self.directory)
			.into_iter()
			.flatten()
			.filter_map(|entry| {
				let path = entry.ok()?.path();
				let is_profile =
					path.extension().is_some_and(|extension| extension == EXTENSION);
				let name = path.file_stem()?.to_str()?.to_owned();
				(is_profile && validate_name(&name).is_ok()).then_some(name)
			})
			.collect();
		if !names.iter().any(|name| is_default(name)) {
			names.push(DEFAULT_PROFILE_NAME.to_owned());
		}
		names.sort_by_key(|name| name.to_lowercase());
		names
	}

	pub fn load(&self, name: &str) -> Crosshair {
		self.file(name).map_or_default(|file| file.load::<Crosshair>()).clamped()
	}

	pub fn save(&self, name: &str, crosshair: &Crosshair) -> Result<(), ProfileError> {
		Ok(self.file(name)?.save(crosshair)?)
	}

	pub fn find(&self, name: &str) -> Option<String> {
		let name = name.to_lowercase();
		self.names().into_iter().find(|existing| existing.to_lowercase() == name)
	}

	pub fn find_unused_name(&self, base: &str) -> String {
		let mut name = shorten(base, "");
		let mut number = 2;
		while self.contains(&name) {
			name = shorten(base, &format!(" {number}"));
			number += 1;
		}
		name
	}

	pub fn create(
		&self,
		name: &str,
		crosshair: &Crosshair,
	) -> Result<String, ProfileError> {
		let name = validate_name(name)?;
		if self.contains(name) {
			return Err(ProfileError::NameTaken);
		}
		self.save(name, crosshair)?;
		Ok(name.to_owned())
	}

	pub fn rename(&self, from: &str, to: &str) -> Result<String, ProfileError> {
		if is_default(from) {
			return Err(ProfileError::DefaultProfile);
		}
		let to = validate_name(to)?;
		let is_other_case = from.to_lowercase() == to.to_lowercase();
		if self.contains(to) && !is_other_case {
			return Err(ProfileError::NameTaken);
		}
		fs::rename(self.path(from)?, self.path(to)?)?;
		Ok(to.to_owned())
	}

	pub fn delete(&self, name: &str) -> Result<(), ProfileError> {
		if is_default(name) {
			return Err(ProfileError::DefaultProfile);
		}
		fs::remove_file(self.path(name)?)?;
		Ok(())
	}

	/// Changes no file, so an unreadable profile only looks like the default.
	pub fn read_all(&self) -> Vec<Profile> {
		self.names()
			.into_iter()
			.map(|name| {
				let crosshair: Option<Crosshair> =
					self.file(&name).ok().and_then(|file| file.read());
				Profile { crosshair: crosshair.unwrap_or_default().clamped(), name }
			})
			.collect()
	}

	pub fn import(&self, profiles: &[Profile]) -> Result<ImportReport, ProfileError> {
		let mut report = ImportReport::default();
		for profile in profiles {
			let base = sanitize_name(&profile.name);
			if let Some(existing) = self.find(&base)
				&& self.load(&existing) == profile.crosshair
			{
				report.unchanged.push(existing);
				continue;
			}
			let name =
				self.create(&self.find_unused_name(&base), &profile.crosshair)?;
			report.imported.push(name);
		}
		Ok(report)
	}

	/// Windows compares file names without their case.
	fn contains(&self, name: &str) -> bool {
		self.find(name).is_some()
	}

	/// The validation keeps every path inside the directory.
	fn path(&self, name: &str) -> Result<PathBuf, ProfileError> {
		Ok(self.directory.join(format!("{}.{EXTENSION}", validate_name(name)?)))
	}

	fn file(&self, name: &str) -> Result<VersionedFile, ProfileError> {
		Ok(VersionedFile {
			directory: self.directory.clone(),
			file_stem: validate_name(name)?.to_owned(),
			version: PROFILE_VERSION,
			migrations: &MIGRATIONS,
		})
	}
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
	pub imported: Vec<String>,
	pub unchanged: Vec<String>,
}

fn sanitize_name(name: &str) -> String {
	let kept: String =
		name.chars().filter(|character| !is_forbidden_in_name(*character)).collect();
	let name = shorten(kept.trim(), "");
	if validate_name(&name).is_ok() { name } else { IMPORTED_NAME.to_owned() }
}

pub fn is_default(name: &str) -> bool {
	name.eq_ignore_ascii_case(DEFAULT_PROFILE_NAME)
}

fn shorten(text: &str, suffix: &str) -> String {
	let length = MAX_NAME_LENGTH - suffix.chars().count();
	let start: String = text.chars().take(length).collect();
	format!("{}{suffix}", start.trim_end())
}

/// Windows forbids these characters, and a period would start the extension.
fn is_forbidden_in_name(character: char) -> bool {
	character.is_control()
		|| matches!(
			character,
			'<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '.'
		)
}

fn validate_name(name: &str) -> Result<&str, ProfileError> {
	let name = name.trim();
	let has_invalid_character = name.chars().any(is_forbidden_in_name);
	let is_valid = !name.is_empty()
		&& name.chars().count() <= MAX_NAME_LENGTH
		&& !has_invalid_character
		&& !RESERVED_NAMES.contains(&name.to_lowercase().as_str());
	if is_valid { Ok(name) } else { Err(ProfileError::InvalidName) }
}

#[derive(Debug)]
pub enum ProfileError {
	InvalidName,
	NameTaken,
	DefaultProfile,
	File(io::Error),
}

impl From<io::Error> for ProfileError {
	fn from(error: io::Error) -> Self {
		Self::File(error)
	}
}

impl fmt::Display for ProfileError {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Self::InvalidName => write!(
				formatter,
				"Use 1 to {MAX_NAME_LENGTH} characters without < > : \" / \\ | ? * or a period. Windows reserves names such as CON and NUL."
			),
			Self::NameTaken => {
				formatter.write_str("Another profile has this name. Use another name.")
			},
			Self::DefaultProfile => formatter
				.write_str("The default profile keeps its name and cannot be deleted."),
			Self::File(error) => {
				write!(
					formatter,
					"Could not change the profile file: {error}. Try again."
				)
			},
		}
	}
}

impl std::error::Error for ProfileError {}
