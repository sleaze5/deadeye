#[expect(dead_code, reason = "The version resource uses only part of the metadata.")]
#[path = "src/metadata.rs"]
mod metadata;

/// Only the settings process needs these libraries, so the main process never loads
/// them.
const SETTINGS_PROCESS_LIBRARIES: [&str; 10] = [
	"comctl32.dll",
	"d3d11.dll",
	"dcomp.dll",
	"dwrite.dll",
	"dxgi.dll",
	"icuuc.dll",
	"ole32.dll",
	"oleaut32.dll",
	"uiautomationcore.dll",
	"winmm.dll",
];

fn main() {
	println!("cargo:rerun-if-changed=src/metadata.rs");
	println!("cargo:rerun-if-changed=Cargo.toml");
	println!("cargo:rerun-if-changed=assets/icon.ico");

	if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
		return;
	}
	println!("cargo:rustc-link-arg-bins=delayimp.lib");
	for library in SETTINGS_PROCESS_LIBRARIES {
		println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{library}");
	}
	// GPUI embeds the manifest.
	winresource::WindowsResource::new()
		.set_icon("assets/icon.ico")
		.set("ProductName", metadata::DISPLAY_NAME)
		.set("FileDescription", metadata::DISPLAY_NAME)
		.set("InternalName", metadata::NAME)
		.set("OriginalFilename", "deadeye.exe")
		.set("Comments", metadata::DESCRIPTION)
		.set("CompanyName", metadata::AUTHOR)
		.set("LegalCopyright", metadata::COPYRIGHT)
		.compile()
		.expect("could not embed the Windows version resource");
}
