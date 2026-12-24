#[cfg(not(windows))]
mod development;
mod settings_process;
#[cfg(windows)]
mod windows;

#[cfg(not(windows))]
pub use development::run;
#[cfg(windows)]
pub use windows::run;
