mod library;
mod transfer;

use serde::{Deserialize, Serialize};

use crate::crosshair::Crosshair;
use crate::storage::Migration;

pub use library::{
	DEFAULT_PROFILE_NAME, ImportReport, ProfileError, ProfileLibrary, is_default,
};
pub use transfer::{ImportError, export_profiles, parse_profiles};

const PROFILE_VERSION: u32 = 1;
const MIGRATIONS: [Migration; PROFILE_VERSION as usize - 1] = [];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
	pub name: String,
	pub crosshair: Crosshair,
}
