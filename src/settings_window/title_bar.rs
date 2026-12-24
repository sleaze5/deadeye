use deadeye::messages::Action;
use deadeye::metadata;
use gpui::{
	AnyElement, Context, Div, Rems, Role, Stateful, Window, WindowControlArea, div,
	prelude::*,
};

use super::assets::Icon;
use super::controls::{
	MenuPlacement, MenuSetup, SelectOption, disabled_icon_button, icon, icon_button,
	switch, text_tooltip,
};
use super::keyboard::Control;
use super::{MenuId, SettingsWindow, theme};

/// The index of Exit in the menu of the app, after the version.
const EXIT_INDEX: usize = 1;

impl SettingsWindow {
	/// The free space of the title bar moves the window.
	pub(super) fn render_title_bar(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Stateful<Div> {
		let is_shown = self.state.is_crosshair_shown;
		let show = switch("show-crosshair", "Show the crosshair in the game", is_shown)
			.on_click(cx.listener(move |settings_window, _, _, _| {
				settings_window.send(Action::ShowCrosshair { is_shown: !is_shown });
			}));
		let labeled_show = div()
			.id("show-in-game")
			.flex()
			.items_center()
			.gap_1p5()
			.tooltip(text_tooltip("Shows or hides the crosshair on your monitor"))
			.child("Show in game")
			.child(show);
		// Without occlusion, a press on a control would drag the window.
		let controls = || div().flex().flex_none().items_center().occlude();
		div()
			.id("title-bar")
			.window_control_area(WindowControlArea::Drag)
			.flex()
			.flex_none()
			.items_center()
			.w_full()
			.h(theme::TITLE_BAR_HEIGHT)
			.border_b_1()
			.border_color(theme::separator())
			.child(
				div()
					.flex()
					.flex_none()
					.w(theme::PROFILE_PANE_WIDTH)
					.h_full()
					.child(controls().child(self.render_app_menu(window, cx))),
			)
			.child(controls().pl_2().gap_1p5().children(self.render_history(cx)))
			.child(div().flex_1())
			.child(controls().mr_4().child(labeled_show))
			.child(controls().h_full().children(caption_buttons(window)))
	}

	/// The name of the app, with its version and Exit in a menu.
	fn render_app_menu(&self, window: &Window, cx: &mut Context<Self>) -> Div {
		let open_menu = self.open_menu_of(MenuId::App);
		let name = metadata::DISPLAY_NAME;
		let trigger = Control::new("app-menu", Role::Button, name, |trigger| {
			trigger
				.aria_expanded(open_menu.is_some())
				.flex()
				.items_center()
				.h(theme::TITLE_BAR_HEIGHT)
				.px(theme::PANE_PADDING)
				.font_weight(theme::WEIGHT_STRONG)
				.cursor_pointer()
				.hover(|trigger| trigger.bg(theme::row_hover()))
				.child(name)
		})
		.focus_inside();
		let setup = MenuSetup {
			id: "app-menu".into(),
			selected_index: None,
			options: vec![
				SelectOption {
					label: "Version".into(),
					detail: metadata::VERSION.into(),
					is_disabled: true,
					..SelectOption::default()
				},
				SelectOption {
					label: "Exit".into(),
					detail: "Also hides the crosshair".into(),
					..SelectOption::default()
				},
			],
			open_menu,
			placement: MenuPlacement::Below,
		};
		let on_select = |settings_window: &mut Self,
		                 index: usize,
		                 _: &mut Window,
		                 _: &mut Context<Self>| {
			if index == EXIT_INDEX {
				settings_window.send(Action::Exit);
			}
		};
		Self::render_menu(MenuId::App, trigger, setup, on_select, window, cx)
	}

	fn render_history(&self, cx: &mut Context<Self>) -> [AnyElement; 2] {
		let undo = if self.history.can_undo() {
			icon_button("undo", Icon::Undo, "Undo")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.undo(cx);
				}))
				.into_any_element()
		} else {
			disabled_icon_button("undo-disabled", Icon::Undo, "Undo", "Nothing to undo")
				.into_any_element()
		};
		let redo = if self.history.can_redo() {
			icon_button("redo", Icon::Redo, "Redo")
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.redo(cx);
				}))
				.into_any_element()
		} else {
			disabled_icon_button("redo-disabled", Icon::Redo, "Redo", "Nothing to redo")
				.into_any_element()
		};
		[undo, redo]
	}
}

fn caption_buttons(window: &Window) -> [Stateful<Div>; 3] {
	let (maximize_icon, maximize_label) = if window.is_maximized() {
		(Icon::Restore, "Restore")
	} else {
		(Icon::Maximize, "Maximize")
	};
	// The square fills its icon, so it looks larger than the other icons.
	let (normal, small) = (theme::ICON_SIZE, theme::SMALL_ICON_SIZE);
	[
		caption_button("Minimize", Icon::Minimize, normal, WindowControlArea::Min),
		caption_button(maximize_label, maximize_icon, small, WindowControlArea::Max),
		caption_button("Close", Icon::Close, normal, WindowControlArea::Close),
	]
}

/// Windows handles the click and shows snap layouts through the control area.
fn caption_button(
	label: &'static str,
	icon_name: Icon,
	icon_size: Rems,
	area: WindowControlArea,
) -> Stateful<Div> {
	div()
		.id(label)
		.role(Role::Button)
		.aria_label(label)
		.flex()
		.flex_none()
		.items_center()
		.justify_center()
		.w(theme::CAPTION_BUTTON_WIDTH)
		.h_full()
		.window_control_area(area)
		.hover(|button| button.bg(theme::row_pressed()))
		.child(icon(icon_name, icon_size, theme::text_muted()))
}
