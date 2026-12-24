use deadeye::crosshair::{Color, Crosshair};
use deadeye::messages::Action;
use deadeye::profiles::{Profile, is_default};
use gpui::{ClickEvent, Context, Div, Img, Role, SharedString, Window, div, prelude::*};

use super::assets::Icon;
use super::controls::{
	MenuPlacement, MenuSetup, SelectOption, heading, icon_button,
	icon_button_with_tooltip, scroll_indicator, selection_bar, switch, text_tooltip,
	wide_row,
};
use super::keyboard::Control;
use super::profile_forms::FormKind;
use super::value_field::property_label;
use super::{MenuId, SettingsWindow, theme};

/// A name up to this length fits into its row with every letter.
const SHORT_NAME_LENGTH: usize = 12;

/// The actions in the menu of the selected profile.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileCommand {
	Rename,
	Duplicate,
	Reset,
	Delete,
}

impl ProfileCommand {
	const ALL: [Self; 4] = [Self::Rename, Self::Duplicate, Self::Reset, Self::Delete];

	fn label(self) -> &'static str {
		match self {
			Self::Rename => "Rename",
			Self::Duplicate => "Duplicate",
			Self::Reset => "Reset crosshair",
			Self::Delete => "Delete",
		}
	}
}

impl SettingsWindow {
	/// The profiles, and below them the settings that belong to no profile.
	pub(super) fn render_profile_pane(
		&mut self,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Div {
		self.silhouettes.keep(&self.state.profiles, window);
		let rows: Vec<Div> = (0..self.state.profiles.len())
			.map(|index| self.render_profile_row(index, window, cx))
			.collect();
		let create = icon_button("create-profile", Icon::Add, "Create a profile")
			.on_click(cx.listener(|settings_window, _, _, _| {
				settings_window.send(Action::CreateProfile);
			}));
		div()
			.flex()
			.flex_none()
			.flex_col()
			.w(theme::PROFILE_PANE_WIDTH)
			.h_full()
			.border_r_1()
			.border_color(theme::separator())
			.child(
				wide_row(heading("Profiles"), create)
					.flex_none()
					.h(theme::PANE_HEADER_HEIGHT)
					.pl(theme::PANE_PADDING)
					.pr_1p5(),
			)
			.child(
				div()
					.relative()
					.flex_1()
					.min_h_0()
					.child(
						div()
							.id("profiles")
							.role(Role::RadioGroup)
							.aria_label("Profiles")
							.track_scroll(&self.profile_scroll)
							.size_full()
							.overflow_y_scroll()
							.children(rows),
					)
					.child(scroll_indicator(self.profile_scroll.clone())),
			)
			.child(
				div()
					.flex()
					.flex_none()
					.flex_col()
					.py_1p5()
					.border_t_1()
					.border_color(theme::separator())
					.children(self.render_shortcuts(cx))
					.child(self.render_startup(cx)),
			)
			.children(self.render_exchange_form(cx))
			.child(self.render_exchange_buttons(cx))
	}

	fn render_profile_row(
		&mut self,
		index: usize,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Div {
		let saved = &self.state.profiles[index];
		let is_selected = saved.name == self.state.settings.profile_name;
		let profile = Profile {
			name: saved.name.clone(),
			// The main process can still have an older edit.
			crosshair: if is_selected { self.state.crosshair } else { saved.crosshair },
		};
		let color = if is_selected { Color::WHITE } else { theme::silhouette_muted() };
		let picture = self.silhouettes.show(
			&profile,
			color,
			theme::PROFILE_PICTURE_SIZE.to_pixels(window.rem_size()),
			window,
		);
		let row = div().flex_none();
		if !is_selected {
			return row.child(
				profile_button(profile.name.clone(), picture, false).on_click(
					cx.listener(move |settings_window, _, _, _| {
						let name = profile.name.clone();
						settings_window.send(Action::SelectProfile { name });
					}),
				),
			);
		}
		let row = row.bg(theme::row_selected()).relative();
		if let Some(name_field) = self.name_field() {
			let field = div()
				.flex()
				.items_center()
				.h(theme::PROFILE_ROW_HEIGHT)
				.pr_1p5()
				.child(picture_cell(picture))
				.child(name_field);
			return row
				.child(field)
				.children(self.render_row_form(cx))
				.child(selection_bar());
		}
		let button = profile_button(profile.name, picture, true).on_click(cx.listener(
			|settings_window, event: &ClickEvent, window, cx| {
				let can_rename = !is_default(settings_window.profile_name());
				if event.click_count() == 2 && can_rename {
					settings_window.open_form(FormKind::Rename, window, cx);
				}
			},
		));
		let menu = div()
			.absolute()
			.top(theme::PROFILE_MENU_TOP)
			.right_1p5()
			.child(self.render_profile_menu(window, cx));
		row.child(button)
			.child(menu)
			.children(self.render_row_form(cx))
			.child(selection_bar())
	}

	fn render_profile_menu(&self, window: &Window, cx: &mut Context<Self>) -> Div {
		let is_default = is_default(self.profile_name());
		let is_reset = self.state.crosshair == Crosshair::default();
		let options = ProfileCommand::ALL.map(|command| {
			let detail = match command {
				ProfileCommand::Rename | ProfileCommand::Delete if is_default => {
					"Not for Default"
				},
				ProfileCommand::Reset if is_reset => "Already reset",
				_ => "",
			};
			SelectOption {
				label: command.label().into(),
				detail: detail.into(),
				is_disabled: !detail.is_empty(),
				..SelectOption::default()
			}
		});
		let open_menu = self.open_menu_of(MenuId::Profile);
		let label = "Profile actions";
		// A tooltip would cover the open menu.
		let tooltip = open_menu.is_none().then_some(label);
		let trigger =
			icon_button_with_tooltip("profile-menu", Icon::More, label.into(), tooltip);
		let setup = MenuSetup {
			id: "profile-menu".into(),
			selected_index: None,
			options: options.into(),
			open_menu,
			placement: MenuPlacement::Below,
		};
		let on_select = |settings_window: &mut Self,
		                 index: usize,
		                 window: &mut Window,
		                 cx: &mut Context<Self>| {
			settings_window.run_command(ProfileCommand::ALL[index], window, cx);
		};
		Self::render_menu(MenuId::Profile, trigger, setup, on_select, window, cx)
	}

	fn run_command(
		&mut self,
		command: ProfileCommand,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		match command {
			ProfileCommand::Rename => self.open_form(FormKind::Rename, window, cx),
			ProfileCommand::Delete => self.open_form(FormKind::Delete, window, cx),
			ProfileCommand::Duplicate => {
				self.send(Action::DuplicateProfile);
			},
			ProfileCommand::Reset => {
				self.edit_crosshair(Crosshair::default(), true, cx);
			},
		}
	}

	fn render_startup(&self, cx: &mut Context<Self>) -> Div {
		let is_on = self.state.starts_with_windows;
		let label = "Start with Windows";
		let startup = switch("start-with-windows", label, is_on).on_click(cx.listener(
			move |settings_window, _, _, _| {
				settings_window.send(Action::SetStartWithWindows { is_on: !is_on });
			},
		));
		wide_row(property_label(label, false, None), startup)
			.h(theme::PANE_ROW_HEIGHT)
			.px(theme::PANE_PADDING)
	}
}

fn profile_button(name: String, picture: Img, is_selected: bool) -> Control {
	let id = SharedString::from(format!("profile-{name}"));
	let label = SharedString::from(name);
	Control::new(id, Role::RadioButton, label.clone(), |row| {
		row.aria_selected(is_selected)
			.flex()
			.items_center()
			.h(theme::PROFILE_ROW_HEIGHT)
			.cursor_pointer()
			.map(|row| {
				if is_selected {
					// Leaves space for the button of the menu.
					row.pr(theme::PROFILE_MENU_SPACE)
				} else {
					row.pr(theme::PANE_PADDING).text_color(theme::text_muted()).hover(
						|row| row.bg(theme::row_hover()).text_color(theme::text()),
					)
				}
			})
			.when(label.chars().count() > SHORT_NAME_LENGTH, |row| {
				row.tooltip(text_tooltip(label.clone()))
			})
			.child(picture_cell(picture))
			.child(div().flex_1().min_w_0().truncate().child(label))
	})
	.focus_inside()
}

fn picture_cell(picture: Img) -> Div {
	div()
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.w(theme::PROFILE_PICTURE_WIDTH)
		.child(picture)
}
