use deadeye::messages::Action;
use deadeye::profiles::Profile;
use gpui::{Context, Div, Rems, Role, SharedString, Window, div, prelude::*};

use super::assets::Icon;
use super::controls::{icon, scroll_indicator, text_tooltip};
use super::keyboard::Control;
use super::{Page, SettingsWindow, theme};

const HALF_TILE_GAP: Rems = Rems(theme::TILE_GAP.0 / 2.0);
const LIST_PADDING: Rems = Rems(theme::STAGE_PADDING.0 - HALF_TILE_GAP.0);

impl SettingsWindow {
	/// The profiles and the pages, at the left edge of the window.
	pub(super) fn render_rail(
		&mut self,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Div {
		self.thumbnails.keep(&self.state.profiles, window);
		let tiles: Vec<Div> = (0..self.state.profiles.len())
			.map(|index| {
				// Keeps the ring visible when the list scrolls to the tile.
				div()
					.flex_none()
					.py(HALF_TILE_GAP)
					.child(self.render_profile_tile(index, window, cx))
			})
			.collect();
		let create =
			rail_button("create-profile", Icon::Add, "Create a profile", false)
				.on_click(cx.listener(|settings_window, _, _, cx| {
					settings_window.show_page(Page::Crosshair, cx);
					settings_window.send(Action::CreateProfile);
				}));
		div()
			.flex()
			.flex_none()
			.flex_col()
			.w(theme::RAIL_WIDTH)
			.h_full()
			.child(
				div()
					.relative()
					.flex()
					.flex_initial()
					.min_h_0()
					.flex_col()
					.child(
						div()
							.id("profiles")
							.role(Role::RadioGroup)
							.aria_label("Profiles")
							.track_scroll(&self.rail_scroll)
							.flex()
							.min_h_0()
							.flex_col()
							.items_center()
							.pt(LIST_PADDING)
							.overflow_y_scroll()
							.children(tiles),
					)
					.child(scroll_indicator(self.rail_scroll.clone())),
			)
			.child(
				div()
					.flex()
					.flex_none()
					.justify_center()
					.pt(HALF_TILE_GAP)
					.child(create),
			)
			.child(
				div()
					.flex()
					.flex_none()
					.flex_col()
					.items_center()
					.mt_auto()
					.py(theme::STAGE_MARGIN)
					.child(self.render_page_button(
						Page::Shortcuts,
						Icon::Shortcuts,
						"Shortcuts",
						cx,
					))
					.child(self.render_page_button(
						Page::App,
						Icon::Settings,
						"App settings",
						cx,
					)),
			)
	}

	fn render_profile_tile(
		&mut self,
		index: usize,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Control {
		let saved = &self.state.profiles[index];
		let is_selected = saved.name == self.state.settings.profile_name;
		let profile = Profile {
			name: saved.name.clone(),
			// The main process can still have an older edit.
			crosshair: if is_selected { self.state.crosshair } else { saved.crosshair },
		};
		let picture = self.thumbnails.show(
			&profile,
			theme::TILE_PICTURE_SIZE.to_pixels(window.rem_size()),
			window,
		);
		let name = profile.name;
		let id = SharedString::from(format!("profile-{name}"));
		Control::new(id, Role::RadioButton, name.clone(), |tile| {
			tile.aria_selected(is_selected)
				.flex()
				.flex_none()
				.items_center()
				.justify_center()
				.size(theme::TILE_SIZE)
				.rounded(theme::TILE_RADIUS)
				.cursor_pointer()
				.map(|tile| {
					if is_selected {
						tile.bg(theme::accent_surface()).child(selection_ring(
							theme::TILE_RADIUS.to_pixels(window.rem_size()),
							theme::accent(),
						))
					} else {
						tile.bg(theme::surface())
							.hover(|tile| tile.bg(theme::control()))
					}
				})
				.tooltip(text_tooltip(name.clone()))
				.child(picture)
		})
		.on_click(cx.listener(move |settings_window, _, _, cx| {
			settings_window.show_page(Page::Crosshair, cx);
			if !is_selected {
				settings_window.send(Action::SelectProfile { name: name.clone() });
			}
		}))
	}

	fn render_page_button(
		&self,
		page: Page,
		icon: Icon,
		label: &'static str,
		cx: &mut Context<Self>,
	) -> Control {
		let is_open = self.page == page;
		rail_button(label, icon, label, is_open).on_click(cx.listener(
			move |settings_window, _, _, cx| {
				let page = if is_open { Page::Crosshair } else { page };
				settings_window.show_page(page, cx);
			},
		))
	}
}

fn rail_button(
	id: &'static str,
	icon_name: Icon,
	label: &'static str,
	is_open: bool,
) -> Control {
	Control::new(id, Role::Button, label, |button| {
		button
			.aria_selected(is_open)
			.flex()
			.flex_none()
			.items_center()
			.justify_center()
			.size(theme::TILE_SIZE)
			.rounded(theme::TILE_RADIUS)
			.when(is_open, |button| button.bg(theme::accent_surface()))
			.when(!is_open, |button| button.hover(|button| button.bg(theme::surface())))
			.cursor_pointer()
			.tooltip(text_tooltip(label))
			.child(icon(
				icon_name,
				theme::LARGE_ICON_SIZE,
				if is_open { theme::accent() } else { theme::text_muted() },
			))
	})
}

/// Marks the selected tile or swatch with a gap around it.
pub(super) fn selection_ring(radius: gpui::Pixels, color: gpui::Rgba) -> Div {
	let distance = theme::RING_WIDTH + theme::RING_GAP;
	div()
		.absolute()
		.top(-distance)
		.bottom(-distance)
		.left(-distance)
		.right(-distance)
		.rounded(radius + distance)
		.border_color(color)
		.border(theme::RING_WIDTH)
}
