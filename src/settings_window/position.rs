use deadeye::messages::{Action, Monitor};
use gpui::{Context, Div, Window, prelude::*};

use super::controls::{
	MenuPlacement, MenuSetup, SelectOption, heading, row, select_field, switch,
	wide_row,
};
use super::sections::section;
use super::value_field::property_label;
use super::{MenuId, SettingsWindow, theme};

const PRIMARY_MONITOR: &str = "Primary monitor";

impl SettingsWindow {
	pub(super) fn render_position(
		&mut self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Div {
		let is_scaled = self.state.settings.follows_windows_scaling;
		let scaling = switch("windows-scaling", "Follow Windows scaling", is_scaled)
			.on_click(cx.listener(move |settings_window, _, _, _| {
				settings_window.send(Action::SetWindowsScaling { is_on: !is_scaled });
			}));
		let scaling_label = property_label("Follow Windows scaling", false, None);
		section(wide_row(heading("Position"), gpui::div()))
			.child(row(
				property_label("Monitor", false, None),
				self.render_monitor_select(window, cx).flex_1(),
			))
			.child(self.render_offset(cx))
			.child(wide_row(scaling_label, scaling).h(theme::CONTROL_HEIGHT))
	}

	fn render_monitor_select(&self, window: &Window, cx: &mut Context<Self>) -> Div {
		let monitors = &self.state.monitors;
		let selected_index = match self.state.settings.monitor.as_ref() {
			None => Some(0),
			Some(name) => monitors
				.iter()
				.position(|monitor| monitor.device_name == *name)
				.map(|index| index + 1),
		};
		let device_names: Vec<Option<String>> = std::iter::once(None)
			.chain(monitors.iter().map(|monitor| Some(monitor.device_name.clone())))
			.collect();
		let open_menu = self.open_menu_of(MenuId::Monitor);
		let field = select_field(
			"monitor".into(),
			"Monitor",
			self.selected_monitor_name().into(),
			open_menu.is_some(),
		);
		let setup = MenuSetup {
			id: "monitor".into(),
			selected_index,
			options: std::iter::once(SelectOption {
				label: PRIMARY_MONITOR.into(),
				..SelectOption::default()
			})
			.chain(monitors.iter().map(monitor_option))
			.collect(),
			open_menu,
			placement: MenuPlacement::Below,
		};
		let on_select = move |settings_window: &mut Self,
		                      index: usize,
		                      _: &mut Window,
		                      _: &mut Context<Self>| {
			let device_name = device_names[index].clone();
			settings_window.send(Action::SelectMonitor { device_name });
		};
		Self::render_menu(MenuId::Monitor, field, setup, on_select, window, cx)
	}

	pub(super) fn selected_monitor_name(&self) -> String {
		match &self.state.settings.monitor {
			None => PRIMARY_MONITOR.to_owned(),
			Some(name) => self
				.state
				.monitors
				.iter()
				.find(|monitor| monitor.device_name == *name)
				.map_or("Not connected".to_owned(), |monitor| {
					monitor.display_name.clone()
				}),
		}
	}

	/// The monitor that shows the crosshair, which is the primary one while the selected
	/// one is not connected.
	pub(super) fn active_monitor(&self) -> Option<&Monitor> {
		let monitors = &self.state.monitors;
		let selected = self.state.settings.monitor.as_ref();
		monitors
			.iter()
			.find(|monitor| Some(&monitor.device_name) == selected)
			.or_else(|| monitors.iter().find(|monitor| monitor.is_primary))
	}
}

fn monitor_option(monitor: &Monitor) -> SelectOption {
	SelectOption {
		label: monitor.display_name.clone().into(),
		detail: monitor_size(monitor).into(),
		..SelectOption::default()
	}
}

pub(super) fn monitor_size(monitor: &Monitor) -> String {
	format!("{} × {}", monitor.width_px, monitor.height_px)
}
