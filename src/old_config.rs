use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::crosshair::Crosshair;
use crate::profiles::{DEFAULT_PROFILE_NAME, Profile, ProfileLibrary};
use crate::settings::Settings;
use crate::storage::read_fields_or_defaults;

const FILE_NAME: &str = "config.json";
const BACKUP_NAME: &str = "config.json.bak";

/// Version 1.0.0 kept the settings and every profile in one file. Moves them to the
/// files of this version, and keeps the old file as a backup.
pub(crate) fn import(data_directory: &Path, library: &ProfileLibrary) {
	if Settings::is_saved(data_directory) {
		return;
	}
	let path = data_directory.join(FILE_NAME);
	let Ok(text) = fs::read_to_string(&path) else {
		return;
	};
	if let Ok(config) = serde_json::from_str::<Value>(&text) {
		let default = Profile {
			name: DEFAULT_PROFILE_NAME.to_owned(),
			crosshair: read_crosshair(&config["default"]),
		};
		let is_saved = library.save(&default.name, &default.crosshair).is_ok();
		let selected = config["active"].as_str().unwrap_or(DEFAULT_PROFILE_NAME);
		let mut settings = Settings {
			follows_windows_scaling: config["windows_scaling"]
				.as_bool()
				.unwrap_or(true),
			..Settings::default()
		};
		for profile in config["profiles"].as_array().into_iter().flatten() {
			let Some(name) = profile["name"].as_str() else {
				continue;
			};
			let imported = Profile {
				name: name.to_owned(),
				crosshair: read_crosshair(&profile["crosshair"]),
			};
			// A profile that cannot be saved stays in the backup.
			let Ok(report) = library.import(&[imported]) else {
				continue;
			};
			if name.to_lowercase() == selected.to_lowercase()
				&& let Some(saved_name) =
					report.imported.into_iter().chain(report.unchanged).next()
			{
				settings.profile_name = saved_name;
			}
		}
		// Without the new files, the next start tries again.
		if !is_saved || settings.save(data_directory).is_err() {
			return;
		}
	}
	// If the rename fails, the saved settings keep the next start from another import.
	let _ = fs::rename(path, data_directory.join(BACKUP_NAME));
}

fn read_crosshair(old: &Value) -> Crosshair {
	let (bars, dot) = (&old["bars"], &old["dot"]);
	let has_side = |side: &str| bars[side].as_bool().unwrap_or(true);
	let is_any_side_shown =
		["top", "bottom", "left", "right"].into_iter().any(has_side);
	let crosshair: Crosshair = read_fields_or_defaults(&json!({
		"bars": {
			"is_shown": is_any_side_shown,
			"has_top": has_side("top") || !is_any_side_shown,
			"has_bottom": has_side("bottom") || !is_any_side_shown,
			"has_left": has_side("left") || !is_any_side_shown,
			"has_right": has_side("right") || !is_any_side_shown,
			"color": bars["color"],
			"length_px": bars["length"],
			"thickness_px": bars["thickness"],
			"gap_px": bars["gap"],
			"shape": read_shape(&bars["shape"]),
			"opacity_percent": read_percentage(&bars["opacity"]),
			"outline": convert_outline(&bars["outline"]),
		},
		"dot": {
			"is_shown": dot["enabled"],
			"color": dot["color"],
			"size_px": dot["size"],
			"shape": read_shape(&dot["shape"]),
			"opacity_percent": read_percentage(&dot["opacity"]),
			"outline": convert_outline(&dot["outline"]),
		},
	}));
	crosshair.clamped()
}

fn convert_outline(old: &Value) -> Value {
	json!({
		"is_shown": old["enabled"],
		"color": old["color"],
		"thickness_px": old["thickness"],
		"opacity_percent": read_percentage(&old["opacity"]),
	})
}

fn read_shape(old: &Value) -> Option<String> {
	old.as_str().map(str::to_lowercase)
}

#[expect(clippy::cast_possible_truncation, reason = "The cast saturates.")]
fn read_percentage(old: &Value) -> Option<i32> {
	old.as_f64().map(|opacity| (opacity * 100.0).round() as i32)
}
