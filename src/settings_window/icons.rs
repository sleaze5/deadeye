#[cfg(windows)]
pub use segoe::*;
#[cfg(not(windows))]
pub use substitutes::*;

#[cfg(windows)]
mod segoe {
	// Segoe MDL2 Assets on Windows 10 has the glyphs of Segoe Fluent Icons.
	pub const FONTS: [&str; 2] = ["Segoe Fluent Icons", "Segoe MDL2 Assets"];

	pub const PROFILE: &str = "\u{E8B7}";
	pub const PREVIEW: &str = "\u{E7B3}";
	pub const BARS: &str = "\u{E710}";
	pub const DOT: &str = "\u{E91F}";
	pub const POSITION: &str = "\u{E7F4}";
	pub const SHORTCUTS: &str = "\u{E765}";
	pub const APP: &str = "\u{E713}";
	pub const CHEVRON_DOWN: &str = "\u{E70D}";
	pub const RESET: &str = "\u{E7A7}";
	pub const ADD: &str = "\u{E710}";
	pub const SUBTRACT: &str = "\u{E738}";
	pub const REMOVE: &str = "\u{E711}";
	pub const CHECK: &str = "\u{E73E}";
	pub const WARNING: &str = "\u{E7BA}";
	pub const MINIMIZE: &str = "\u{E921}";
	pub const MAXIMIZE: &str = "\u{E922}";
	pub const RESTORE: &str = "\u{E923}";
	pub const CLOSE: &str = "\u{E8BB}";
}

/// Linux has no Segoe fonts.
#[cfg(not(windows))]
mod substitutes {
	pub const FONTS: [&str; 1] = ["DejaVu Sans"];

	pub const PROFILE: &str = "▤";
	pub const PREVIEW: &str = "◉";
	pub const BARS: &str = "+";
	pub const DOT: &str = "●";
	pub const POSITION: &str = "▭";
	pub const SHORTCUTS: &str = "⌨";
	pub const APP: &str = "⚙";
	pub const CHEVRON_DOWN: &str = "▾";
	pub const RESET: &str = "↺";
	pub const ADD: &str = "+";
	pub const SUBTRACT: &str = "−";
	pub const REMOVE: &str = "✕";
	pub const CHECK: &str = "✓";
	pub const WARNING: &str = "⚠";
	pub const MINIMIZE: &str = "−";
	pub const MAXIMIZE: &str = "□";
	pub const RESTORE: &str = "❐";
	pub const CLOSE: &str = "✕";
}
