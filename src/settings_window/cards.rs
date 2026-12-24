use deadeye::messages::{Action, Monitor};
use gpui::{AnyElement, Context, Div, Window, div, prelude::*};

use super::controls::{
	Panel, SelectOption, SelectSetup, button, card, card_header, muted_text, row,
	select, switch,
};
use super::fields::NumberField;
use super::{SelectId, SettingsWindow, icons};

impl SettingsWindow {
	pub(super) fn render_position(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Panel {
		let is_scaled = self.state.settings.follows_windows_scaling;
		let is_centered =
			self.state.crosshair.offset == deadeye::crosshair::Offset::default();
		let center = (!is_centered).then(|| {
			button("center", "Center")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					let mut crosshair = settings_window.state.crosshair;
					crosshair.offset = deadeye::crosshair::Offset::default();
					settings_window.edit_crosshair(crosshair, true, cx);
				}))
				.into_any_element()
		});
		card(card_header(&self.icon_font, icons::POSITION, "Position", center))
			.child(row(
				"Monitor",
				div().flex_1().min_w_0().child(self.render_monitor_select(window, cx)),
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
			.child(
				row(
					"Scaling",
					switch(
						"windows-scaling",
						"Follow the scaling of Windows",
						is_scaled,
					)
					.on_click(cx.listener(
						move |settings_window, _, _, _| {
							settings_window
								.send(Action::SetWindowsScaling { is_on: !is_scaled });
						},
					)),
				)
				.child(muted_text("Follow the scaling of Windows")),
			)
	}

	fn render_monitor_select(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> AnyElement {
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
			icon_font: self.icon_font.clone(),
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

	pub(super) fn render_app(&self, cx: &mut Context<Self>) -> Panel {
		let starts_with_windows = self.state.starts_with_windows;
		let exit = button("exit", "Exit")
			.on_click(cx.listener(|settings_window, _, _, _| {
				settings_window.send(Action::Exit);
			}))
			.into_any_element();
		card(card_header(&self.icon_font, icons::APP, "App", Some(exit))).child(
			row(
				"Startup",
				switch("start-with-windows", "Start with Windows", starts_with_windows)
					.on_click(cx.listener(move |settings_window, _, _, _| {
						settings_window.send(Action::SetStartWithWindows {
							is_on: !starts_with_windows,
						});
					})),
			)
			.child(muted_text("Start with Windows")),
		)
	}

	pub(super) fn render_notices(&self) -> Option<Div> {
		let disconnected = (!self.state.is_monitor_connected).then(|| {
			super::controls::notice(
				"monitor-notice",
				&self.icon_font,
				"The selected monitor is not connected. The crosshair is on the primary monitor until it returns.",
			)
		});
		let save_problem = self.state.save_problem.clone().map(|problem| {
			super::controls::notice("save-notice", &self.icon_font, problem)
		});
		let failure = self.failure.clone().map(|failure| {
			super::controls::notice("failure-notice", &self.icon_font, failure)
		});
		let notices: Vec<_> =
			[disconnected, save_problem, failure].into_iter().flatten().collect();
		(!notices.is_empty()).then(|| div().flex().flex_col().gap_2().children(notices))
	}
}

fn monitor_option(monitor: &Monitor) -> SelectOption {
	SelectOption {
		label: monitor.display_name.clone().into(),
		detail: format!("{} × {}", monitor.width_px, monitor.height_px).into(),
	}
}
