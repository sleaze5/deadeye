use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{env, fs, process};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// An empty directory that the end of the test deletes.
pub struct TemporaryDirectory(PathBuf);

impl TemporaryDirectory {
	pub fn new() -> Self {
		let number = COUNTER.fetch_add(1, Ordering::Relaxed);
		let path =
			env::temp_dir().join(format!("deadeye-test-{}-{number}", process::id()));
		fs::create_dir_all(&path).expect("the temporary directory is writable");
		Self(path)
	}

	pub fn path(&self) -> &Path {
		&self.0
	}
}

impl Drop for TemporaryDirectory {
	fn drop(&mut self) {
		let _ = fs::remove_dir_all(&self.0);
	}
}
