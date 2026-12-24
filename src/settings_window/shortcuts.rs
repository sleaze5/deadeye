use deadeye::messages::Action;
use deadeye::settings::ShortcutAction;
use deadeye::shortcut::{Shortcut, ShortcutModifiers};
use gpui::{Context, Div, FocusHandle, KeyDownEvent, Role, SharedString, div, prelude::*};

use super::controls::{Tone, button, text_tooltip, toned_text, wide_row};
use super::keyboard::Control;
use super::value_field::property_label;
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
	pub(super) fn render_shortcuts(&self, cx: &mut Context<Self>) -> [Div; 2] {
		ShortcutAction::ALL.map(|action| self.render_shortcut(action, cx))
	}

	fn render_shortcut(&self, action: ShortcutAction, cx: &mut Context<Self>) -> Div {
		let recorder = &self.shortcut_recorder;
		let shortcut = self.state.settings.shortcuts.get(action);
		let is_recording = recorder.recorded == Some(action);
		let (name, description) = match action {
			ShortcutAction::ShowOrHide => {
				("Turn on or off", "Turn the crosshair on or off")
			},
			ShortcutAction::NextProfile => ("Next profile", "Select the next profile"),
		};
		let id = |part: &str| SharedString::from(format!("{action:?}-{part}"));
		let keys = if is_recording {
			div()
				.id(id("recorder"))
				.role(Role::Status)
				.aria_label(format!("{description}: press the keys"))
				.track_focus(&recorder.focus)
				.on_key_down(cx.listener(|settings_window, event, _, cx| {
					settings_window.follow_shortcut_key(event, cx);
				}))
				.text_color(theme::accent())
				.child("Press the keys")
				.into_any_element()
		} else {
			self.render_recorded_keys(id("keys"), action, description, cx)
				.into_any_element()
		};
		let line = wide_row(property_label(name, is_recording, None), keys)
			.h(theme::PANE_ROW_HEIGHT)
			.pl(theme::PANE_PADDING)
			// The text of the keys ends at the padding of the pane.
			.pr(if is_recording { theme::PANE_PADDING } else { theme::KEYS_PADDING });
		let problem = if is_recording {
			recorder.problem.clone()
		} else {
			self.state.refused_shortcuts.contains(&action).then(|| {
				"Another app already uses this shortcut. Record another one.".to_owned()
			})
		};
		let buttons = is_recording.then(|| {
			let cancel = button(id("cancel"), "Cancel").on_click(cx.listener(
				|settings_window, _, _, cx| {
					settings_window.stop_recording();
					cx.notify();
				},
			));
			let remove = button(id("remove"), "Remove").on_click(cx.listener(
				move |settings_window, _, _, cx| {
					settings_window.remove_shortcut(action, cx);
				},
			));
			let remove = shortcut.is_some().then_some(remove);
			div().flex().gap_1p5().children(remove).child(cancel)
		});
		let details = div()
			.flex()
			.flex_col()
			.gap_2()
			.px(theme::PANE_PADDING)
			.when(problem.is_some() || is_recording, Styled::pb_2)
			.children(problem.map(|problem| toned_text(problem, Tone::Warning)))
			.children(buttons);
		div().child(line).child(details)
	}

	/// The keys of the shortcut. A click records others.
	fn render_recorded_keys(
		&self,
		id: SharedString,
		action: ShortcutAction,
		description: &'static str,
		cx: &mut Context<Self>,
	) -> Control {
		let shortcut = self.state.settings.shortcuts.get(action);
		let keys = shortcut.map_or("Not set".to_owned(), ToString::to_string);
		Control::new(id, Role::Button, format!("{description}: {keys}"), |control| {
			control
				.flex()
				.flex_none()
				.items_center()
				.h(theme::RESET_SIZE)
				.px_1p5()
				.rounded(theme::RADIUS)
				.text_size(theme::TEXT_SMALL)
				.when(shortcut.is_none(), |control| {
					control.text_color(theme::text_low())
				})
				.cursor_pointer()
				.hover(|control| control.bg(theme::row_selected()))
				.tooltip(text_tooltip("Record a shortcut"))
				.child(keys)
		})
		.on_click(cx.listener(move |settings_window, _, window, cx| {
			settings_window.stop_recording();
			settings_window.send(Action::PauseShortcuts { is_paused: true });
			settings_window.shortcut_recorder.recorded = Some(action);
			window.focus(&settings_window.shortcut_recorder.focus, cx);
			cx.notify();
		}))
	}

	fn remove_shortcut(&mut self, action: ShortcutAction, cx: &mut Context<Self>) {
		self.send(Action::SetShortcut { action, shortcut: None });
		self.stop_recording();
		cx.notify();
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
