use deadeye::messages::Action;
use deadeye::settings::ShortcutAction;
use deadeye::shortcut::{Shortcut, ShortcutModifiers};
use gpui::{Context, Div, FocusHandle, KeyDownEvent, Role, SharedString, div, prelude::*};

use super::assets::Icon;
use super::controls::{Tone, button, card, icon_button, toned_text};
use super::{SettingsWindow, theme};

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
	pub(super) fn render_shortcuts_page(&self, cx: &mut Context<Self>) -> Vec<Div> {
		let header = Self::render_page_header("Shortcuts", cx);
		std::iter::once(header)
			.chain(ShortcutAction::ALL.map(|action| self.render_shortcut(action, cx)))
			.collect()
	}

	fn render_shortcut(&self, action: ShortcutAction, cx: &mut Context<Self>) -> Div {
		let recorder = &self.shortcut_recorder;
		let shortcut = self.state.settings.shortcuts.get(action);
		let is_recording = recorder.recorded == Some(action);
		let (text, color) = match (shortcut, is_recording) {
			(_, true) => ("Press the keys".to_owned(), theme::accent()),
			(Some(shortcut), false) => (shortcut.to_string(), theme::text()),
			(None, false) => ("None".to_owned(), theme::text_muted()),
		};
		let label = match action {
			ShortcutAction::ShowOrHide => "Show or hide the crosshair",
			ShortcutAction::NextProfile => "Select the next profile",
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
			.flex_1()
			.min_w_0()
			.truncate()
			.text_size(theme::TEXT_HEADING)
			.font_weight(theme::WEIGHT_STRONG)
			.text_color(color)
			.child(text);
		let controls = div().flex().items_center().gap_2().child(keys);
		let controls = if is_recording {
			controls.child(button(id("cancel"), "Cancel").on_click(cx.listener(
				|settings_window, _, _, cx| {
					settings_window.stop_recording();
					cx.notify();
				},
			)))
		} else {
			controls.child(button(id("record"), "Record").on_click(cx.listener(
				move |settings_window, _, window, cx| {
					settings_window.stop_recording();
					settings_window.send(Action::PauseShortcuts { is_paused: true });
					settings_window.shortcut_recorder.recorded = Some(action);
					window.focus(&settings_window.shortcut_recorder.focus, cx);
					cx.notify();
				},
			)))
		};
		let can_remove = shortcut.is_some() && !is_recording;
		let controls = controls.when(can_remove, |controls| {
			controls.child(
				icon_button(id("remove"), Icon::Close, "Remove the shortcut").on_click(
					cx.listener(move |settings_window, _, _, _| {
						settings_window
							.send(Action::SetShortcut { action, shortcut: None });
					}),
				),
			)
		});
		let problem = if is_recording {
			recorder.problem.clone()
		} else {
			self.state.refused_shortcuts.contains(&action).then(|| {
				"Another app already uses this shortcut. Record another one.".to_owned()
			})
		};
		card()
			.child(div().text_color(theme::text_muted()).child(label))
			.child(controls)
			.children(problem.map(|problem| toned_text(problem, Tone::Warning)))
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
