use gpui::{Div, Stateful};

use super::SettingsWindow;
use super::controls::notice;

impl SettingsWindow {
	/// States of the app that the user should know, above the viewport.
	pub(super) fn render_notices(&self) -> Vec<Stateful<Div>> {
		let disconnected = (!self.state.is_monitor_connected).then(|| {
			notice(
				"monitor-notice",
				"The selected monitor is not connected. The crosshair is on the primary monitor until it returns.",
			)
		});
		let save_problem =
			self.state.save_problem.clone().map(|text| notice("save-notice", text));
		let failure = self.failure.clone().map(|text| notice("failure-notice", text));
		[disconnected, save_problem, failure].into_iter().flatten().collect()
	}
}
