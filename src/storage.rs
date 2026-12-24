use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::metadata;

pub(crate) type Migration = fn(Map<String, Value>) -> Map<String, Value>;

pub(crate) struct VersionedFile {
	pub directory: PathBuf,
	pub file_stem: String,
	pub version: u32,
	/// Index 0 migrates version 1 to version 2.
	pub migrations: &'static [Migration],
}

#[derive(Serialize)]
struct Document<'a, T> {
	version: u32,
	#[serde(flatten)]
	contents: &'a T,
}

/// Monitor names belong to one computer, so the files do not roam.
pub fn find_data_directory() -> Option<PathBuf> {
	#[cfg(windows)]
	let parent = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
	#[cfg(not(windows))]
	let parent = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
		Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share"))
	});
	Some(parent?.join(metadata::DATA_DIRECTORY))
}

impl VersionedFile {
	pub fn exists(&self) -> bool {
		self.path("json").exists()
	}

	/// Keeps an unreadable file as a backup.
	pub fn load<T: Serialize + DeserializeOwned + Default>(&self) -> T {
		self.read().unwrap_or_else(|| {
			// Without a backup, the next save replaces the unreadable file.
			let _ = fs::rename(self.path("json"), self.path("json.bak"));
			T::default()
		})
	}

	/// Returns the default for a missing file, and `None` for an unreadable one.
	pub fn read<T: Serialize + DeserializeOwned + Default>(&self) -> Option<T> {
		let text = match fs::read_to_string(self.path("json")) {
			Ok(text) => text,
			Err(error) if error.kind() == io::ErrorKind::NotFound => {
				return Some(T::default());
			},
			Err(_) => return None,
		};
		let Ok(Value::Object(document)) = serde_json::from_str(&text) else {
			return None;
		};
		migrate(document, self.version, self.migrations).ok()
	}

	pub fn save<T: Serialize>(&self, contents: &T) -> io::Result<()> {
		fs::create_dir_all(&self.directory)?;
		let document = Document { version: self.version, contents };
		let text = serde_json::to_string_pretty(&document)?;
		let temporary_path = self.path("json.tmp");
		let mut file = File::create(&temporary_path)?;
		file.write_all(text.as_bytes())?;
		file.sync_all()?;
		drop(file);
		// On Windows, a rename replaces the old file in one step.
		fs::rename(temporary_path, self.path("json"))
	}

	fn path(&self, extension: &str) -> PathBuf {
		self.directory.join(format!("{}.{extension}", self.file_stem))
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MigrationError {
	Invalid,
	Newer,
}

pub(crate) fn migrate<T: Serialize + DeserializeOwned + Default>(
	mut document: Map<String, Value>,
	current_version: u32,
	migrations: &[Migration],
) -> Result<T, MigrationError> {
	let version = document
		.remove("version")
		.and_then(|version| version.as_u64())
		.and_then(|version| usize::try_from(version).ok())
		.filter(|version| *version > 0)
		.ok_or(MigrationError::Invalid)?;
	if version > current_version as usize {
		return Err(MigrationError::Newer);
	}
	for migrate in &migrations[version - 1..] {
		document = migrate(document);
	}
	Ok(read_fields_or_defaults(&Value::Object(document)))
}

/// Takes each valid field of the document, and the default of every other field.
pub(crate) fn read_fields_or_defaults<T>(document: &Value) -> T
where
	T: Serialize + DeserializeOwned + Default,
{
	let Ok(mut fields) = serde_json::to_value(T::default()) else {
		return T::default();
	};
	for pointer in field_pointers(&fields, "") {
		let (Some(saved), Some(field)) =
			(document.pointer(&pointer), fields.pointer_mut(&pointer))
		else {
			continue;
		};
		let default = std::mem::replace(field, saved.clone());
		if T::deserialize(&fields).is_err()
			&& let Some(field) = fields.pointer_mut(&pointer)
		{
			*field = default;
		}
	}
	T::deserialize(&fields).unwrap_or_default()
}

fn field_pointers(value: &Value, parent: &str) -> Vec<String> {
	match value {
		Value::Object(fields) => fields
			.iter()
			.flat_map(|(key, value)| field_pointers(value, &format!("{parent}/{key}")))
			.collect(),
		_ => vec![parent.to_owned()],
	}
}
