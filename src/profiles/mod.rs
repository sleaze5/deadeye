mod library;
mod transfer;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::crosshair::Crosshair;
use crate::storage::Migration;

pub use library::{
	DEFAULT_PROFILE_NAME, ImportReport, ProfileError, ProfileLibrary, is_default,
};
pub use transfer::{ImportError, export_profiles, parse_profiles};

const PROFILE_VERSION: u32 = 2;
const MIGRATIONS: [Migration; PROFILE_VERSION as usize - 1] = [add_direction_of_bars];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
	pub name: String,
	pub crosshair: Crosshair,
}

fn add_direction_of_bars(mut profile: Map<String, Value>) -> Map<String, Value> {
	if let Some(Value::Object(bars)) = profile.get_mut("bars") {
		bars.insert("is_angled".to_owned(), Value::Bool(false));
	}
	profile
}
