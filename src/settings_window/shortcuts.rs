use deadeye::messages::Action;
use deadeye::settings::ShortcutAction;
use deadeye::shortcut::{Shortcut, ShortcutModifiers};
use gpui::{Context, Div, FocusHandle, KeyDownEvent, Role, SharedString, div, prelude::*};

use super::controls::{
	Panel, Tone, badge, button, card, card_header, icon_button, row, text_tooltip,
	toned_text,
};
use super::{SettingsWindow, icons, theme};

const MODIFIER_KEYS: [&str; 8] =
	["control", "ctrl", "alt", "shift", "platform", "win", "function", "capslock"];

pub(super) struct ShortcutRecorder {
	focus: FocusHandle,
	recorded: Option<ShortcutAction>,
	problem: Option<String>,
}

impl ShortcutRecorder {
	pub(super) fn new(focus: FocusHandle) -> Self {
		Self { focus, recorded: None, problem: None }
	}
}

impl SettingsWindow {
	pub(super) fn render_shortcuts(&self, cx: &mut Context<Self>) -> Panel {
		card(card_header(&self.icon_font, icons::SHORTCUTS, "Shortcuts", None))
			.children(
				ShortcutAction::ALL.map(|action| self.render_shortcut(action, cx)),
			)
			.children(
				self.shortcut_recorder
					.problem
					.clone()
					.map(|problem| toned_text(problem, Tone::Warning)),
			)
	}

	fn render_shortcut(&self, action: ShortcutAction, cx: &mut Context<Self>) -> Div {
		let recorder = &self.shortcut_recorder;
		let shortcut = self.state.settings.shortcuts.get(action);
		let is_recording = recorder.recorded == Some(action);
		let (text, color) = match (shortcut, is_recording) {
			(_, true) => ("Press a shortcut".to_owned(), theme::text_muted()),
			(Some(shortcut), false) => (shortcut.to_string(), theme::text()),
			(None, false) => ("None".to_owned(), theme::text_muted()),
		};
		let (label, tooltip) = match action {
			ShortcutAction::ShowOrHide => {
				("Show/hide", "Shows or hides the crosshair from any app")
			},
			ShortcutAction::NextProfile => {
				("Next profile", "Selects the next profile from any app")
			},
		};
		let id = |part: &str| SharedString::from(format!("{action:?}-{part}"));
		let keys = div()
			.id(id("keys"))
			.role(Role::Status)
			.aria_label(format!("{label}: {text}"))
			.when(is_recording, |keys| keys.track_focus(&recorder.focus))
			.on_key_down(cx.listener(|settings_window, event, _, cx| {
				settings_window.follow_shortcut_key(event, cx);
			}))
			.flex()
			.items_center()
			.flex_1()
			.max_w(theme::SHORTCUT_WIDTH)
			.min_w_0()
			.h(theme::CONTROL_HEIGHT)
			.px_2()
			.rounded(theme::RADIUS)
			.border_1()
			.border_color(if is_recording {
				theme::focus_border()
			} else {
				theme::control_border()
			})
			.bg(theme::inset())
			.text_xs()
			.font_family(theme::MONOSPACE_FONT)
			.text_color(color)
			.tooltip(text_tooltip(tooltip))
			.child(div().truncate().child(text));
		let row = row(label, keys);
		if is_recording {
			return row.child(button(id("cancel"), "Cancel").on_click(cx.listener(
				|settings_window, _, _, cx| {
					settings_window.stop_recording();
					cx.notify();
				},
			)));
		}
		let is_refused = self.state.refused_shortcuts.contains(&action);
		row.child(button(id("record"), "Record").on_click(cx.listener(
			move |settings_window, _, window, cx| {
				settings_window.stop_recording();
				settings_window.send(Action::PauseShortcuts { is_paused: true });
				settings_window.shortcut_recorder.recorded = Some(action);
				window.focus(&settings_window.shortcut_recorder.focus, cx);
				cx.notify();
			},
		)))
		.when(shortcut.is_some(), |row| {
			row.child(
				icon_button(
					id("remove"),
					&self.icon_font,
					icons::REMOVE,
					"Remove the shortcut",
				)
				.on_click(cx.listener(
					move |settings_window, _, _, _| {
						settings_window
							.send(Action::SetShortcut { action, shortcut: None });
					},
				)),
			)
		})
		.when(is_refused, |row| {
			row.child(
				div()
					.id(id("refused"))
					.tooltip(text_tooltip(
						"Another app already uses this shortcut. Record another one",
					))
					.child(badge("In use")),
			)
		})
	}

	pub(super) fn is_recording(&self) -> bool {
		self.shortcut_recorder.recorded.is_some()
	}

	pub(super) fn stop_recording(&mut self) {
		self.shortcut_recorder.problem = None;
		if self.shortcut_recorder.recorded.take().is_some() {
			self.send(Action::PauseShortcuts { is_paused: false });
		}
	}

	fn follow_shortcut_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
		let Some(action) = self.shortcut_recorder.recorded else {
			return;
		};
		cx.stop_propagation();
		let keystroke = &event.keystroke;
		if keystroke.key == "escape" {
			self.stop_recording();
		} else if !MODIFIER_KEYS.contains(&keystroke.key.as_str()) {
			let modifiers = ShortcutModifiers {
				control: keystroke.modifiers.control,
				alt: keystroke.modifiers.alt,
				shift: keystroke.modifiers.shift,
				windows: keystroke.modifiers.platform,
			};
			match Shortcut::new(modifiers, &keystroke.key) {
				Ok(shortcut) => {
					let shortcut = Some(shortcut);
					self.send(Action::SetShortcut { action, shortcut });
					self.stop_recording();
				},
				Err(error) => self.shortcut_recorder.problem = Some(error.to_string()),
			}
		}
		cx.notify();
	}
}
