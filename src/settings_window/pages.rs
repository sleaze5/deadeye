use deadeye::messages::{Action, Monitor};
use deadeye::metadata;
use gpui::{Context, Div, Window, div, prelude::*};

use super::assets::Icon;
use super::controls::{
	SelectOption, SelectSetup, button, card, icon_button, muted_text, notice, row,
	select, switch, title, wide_row,
};
use super::fields::NumberField;
use super::{Page, SelectId, SettingsWindow};

impl SettingsWindow {
	/// The title of a page, with a button that leads back to the crosshair.
	pub(super) fn render_page_header(
		text: &'static str,
		cx: &mut Context<Self>,
	) -> Div {
		div().flex().flex_none().items_center().gap_3().mb_2().child(title(text)).child(
			icon_button("back", Icon::Close, "Back to the crosshair").on_click(
				cx.listener(|settings_window, _, _, cx| {
					settings_window.show_page(Page::Crosshair, cx);
				}),
			),
		)
	}

	pub(super) fn render_app_page(&self, cx: &mut Context<Self>) -> Vec<Div> {
		let starts_with_windows = self.state.starts_with_windows;
		let startup =
			switch("start-with-windows", "Start with Windows", starts_with_windows)
				.on_click(cx.listener(move |settings_window, _, _, _| {
					settings_window.send(Action::SetStartWithWindows {
						is_on: !starts_with_windows,
					});
				}));
		let exit =
			button("exit", "Exit").on_click(cx.listener(|settings_window, _, _, _| {
				settings_window.send(Action::Exit);
			}));
		let exit_label = div()
			.child("Exit Deadeye")
			.child(muted_text("This also hides the crosshair."));
		vec![
			Self::render_page_header("App settings", cx),
			card().child(wide_row("Start with Windows", startup)),
			card().child(wide_row(exit_label, exit)),
			muted_text(format!("{} {}", metadata::DISPLAY_NAME, metadata::VERSION)),
		]
	}

	pub(super) fn render_position(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let is_scaled = self.state.settings.follows_windows_scaling;
		let scaling =
			switch("windows-scaling", "Follow the scaling of Windows", is_scaled)
				.on_click(cx.listener(move |settings_window, _, _, _| {
					settings_window
						.send(Action::SetWindowsScaling { is_on: !is_scaled });
				}));
		div()
			.flex()
			.flex_col()
			.gap_4()
			.child(row(
				"Monitor",
				self.render_monitor_select(window, cx).flex_1().min_w_0(),
			))
			.child(self.render_nudge_row(
				NumberField::HorizontalOffset,
				["Move left", "Move right"],
				cx,
			))
			.child(self.render_nudge_row(
				NumberField::VerticalOffset,
				["Move up", "Move down"],
				cx,
			))
			.child(wide_row("Follow the scaling of Windows", scaling))
	}

	fn render_monitor_select(&self, window: &Window, cx: &mut Context<Self>) -> Div {
		let monitors = &self.state.monitors;
		let selected = self.state.settings.monitor.as_ref();
		let selected_index = match selected {
			None => Some(0),
			Some(name) => monitors
				.iter()
				.position(|monitor| monitor.device_name == *name)
				.map(|index| index + 1),
		};
		let selected_label = match selected_index {
			None => "Not connected".to_owned(),
			Some(0) => "Primary monitor".to_owned(),
			Some(index) => monitors[index - 1].display_name.clone(),
		};
		let device_names: Vec<Option<String>> = std::iter::once(None)
			.chain(monitors.iter().map(|monitor| Some(monitor.device_name.clone())))
			.collect();
		let setup = SelectSetup {
			id: "monitor-select".into(),
			label: "Monitor",
			selected_label: selected_label.into(),
			selected_index,
			options: std::iter::once(SelectOption {
				label: "Primary monitor".into(),
				..SelectOption::default()
			})
			.chain(monitors.iter().map(monitor_option))
			.collect(),
			open_menu: self.open_menu_of(SelectId::Monitor),
		};
		select(
			setup,
			move |settings_window: &mut Self, event, window, cx| {
				if let Some(index) = settings_window.follow_select_event(
					SelectId::Monitor,
					event,
					window,
					cx,
				) {
					settings_window.send(Action::SelectMonitor {
						device_name: device_names[index].clone(),
					});
				}
			},
			window,
			cx,
		)
	}

	pub(super) fn render_notices(&self) -> Option<Div> {
		let disconnected = (!self.state.is_monitor_connected).then(|| {
			notice(
				"monitor-notice",
				"The selected monitor is not connected. The crosshair is on the primary monitor until it returns.",
			)
		});
		let save_problem =
			self.state.save_problem.clone().map(|text| notice("save-notice", text));
		let failure = self.failure.clone().map(|text| notice("failure-notice", text));
		let notices: Vec<_> =
			[disconnected, save_problem, failure].into_iter().flatten().collect();
		(!notices.is_empty()).then(|| {
			div().flex().flex_none().flex_col().gap_2().mb_2().children(notices)
		})
	}
}

fn monitor_option(monitor: &Monitor) -> SelectOption {
	SelectOption {
		label: monitor.display_name.clone().into(),
		detail: format!("{} × {}", monitor.width_px, monitor.height_px).into(),
		is_disabled: false,
	}
}
