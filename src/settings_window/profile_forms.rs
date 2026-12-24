use std::fs;
use std::path::{Path, PathBuf};

use deadeye::messages::{Action, ExportScope, ImportSource, Reply};
use deadeye::profiles::ImportReport;
use gpui::{
	ClipboardItem, Context, Div, Entity, PathPromptOptions, Role, SharedString,
	Subscription, Window, div, prelude::*,
};

use super::controls::{
	Tone, button, muted_text, option_button, options_row, primary_button, toned_text,
};
use super::keyboard::Control;
use super::text_field::{TextField, TextFieldEvent};
use super::{SettingsWindow, theme};

const EXPORT_SCOPES: [(ExportScope, &str); 2] =
	[(ExportScope::Current, "Selected"), (ExportScope::All, "All")];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FormKind {
	Rename,
	Delete,
	Export(ExportScope),
	Import,
}

#[derive(Clone, Copy)]
enum ExportTarget {
	File(ExportScope),
	Clipboard(ExportScope),
}

struct FormMessage {
	text: String,
	tone: Tone,
}

pub(super) struct ProfileForm {
	kind: FormKind,
	name: Option<(Entity<TextField>, Subscription)>,
	message: Option<FormMessage>,
	/// The number of the request that the form waits for.
	submitted: Option<u64>,
	export_target: Option<ExportTarget>,
}

impl SettingsWindow {
	pub(super) fn open_form(
		&mut self,
		kind: FormKind,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let name = (kind == FormKind::Rename).then(|| {
			let name = self.profile_name().to_owned();
			let field = cx.new(|cx| TextField::new("Name", name, window, cx));
			let subscription = cx.subscribe(
				&field,
				|settings_window, _, event: &TextFieldEvent, cx| {
					match event {
						TextFieldEvent::Submit => {
							settings_window.submit_profile_form(cx);
						},
						TextFieldEvent::Cancel => settings_window.profile_form = None,
					}
					cx.notify();
				},
			);
			(field, subscription)
		});
		self.profile_form = Some(ProfileForm {
			kind,
			name,
			message: None,
			submitted: None,
			export_target: None,
		});
		cx.notify();
	}

	/// The field that replaces the name of the selected profile while the user renames
	/// it.
	pub(super) fn name_field(&self) -> Option<Entity<TextField>> {
		let (field, _) = self.profile_form.as_ref()?.name.as_ref()?;
		Some(field.clone())
	}

	/// The form that belongs to the selected profile, in the row of the profile.
	pub(super) fn render_row_form(&self, cx: &mut Context<Self>) -> Option<Div> {
		let form = self.profile_form.as_ref()?;
		let content = match form.kind {
			FormKind::Rename => div()
				.children([submit_button("Rename", cx), dismiss_button("Cancel", cx)]),
			FormKind::Delete => div()
				.child(div().w_full().child(format!(
					"Delete {}? You cannot undo it.",
					self.profile_name()
				)))
				.child(submit_button("Delete", cx))
				.child(dismiss_button("Cancel", cx)),
			FormKind::Export(_) | FormKind::Import => return None,
		};
		let content =
			content.flex().flex_wrap().gap_1p5().children(render_message(form));
		Some(content.px(theme::PANE_PADDING).pt_1().pb_3())
	}

	/// The buttons of the forms that import and export profiles.
	pub(super) fn render_exchange_buttons(&self, cx: &mut Context<Self>) -> Div {
		let open_kind = self.profile_form.as_ref().map(|form| form.kind);
		let forms = [
			("Import", FormKind::Import, open_kind == Some(FormKind::Import)),
			(
				"Export",
				FormKind::Export(ExportScope::Current),
				matches!(open_kind, Some(FormKind::Export(_))),
			),
		];
		div()
			.flex()
			.flex_none()
			.h(theme::PANE_BUTTON_HEIGHT)
			.border_t_1()
			.border_color(theme::separator())
			.children(forms.map(|(label, kind, is_open)| {
				Control::new(label, Role::Button, label, |button| {
					button
						.aria_expanded(is_open)
						.flex()
						.flex_1()
						.items_center()
						.justify_center()
						.h_full()
						.border_color(theme::separator())
						.when(kind == FormKind::Import, Styled::border_r_1)
						.cursor_pointer()
						.map(|button| {
							if is_open {
								button.bg(theme::row_selected())
							} else {
								button.text_color(theme::text_muted()).hover(|button| {
									button
										.bg(theme::row_hover())
										.text_color(theme::text())
								})
							}
						})
						.child(label)
				})
				.focus_inside()
				.on_click(cx.listener(
					move |settings_window, _, window, cx| {
						if is_open {
							settings_window.profile_form = None;
							cx.notify();
						} else {
							settings_window.open_form(kind, window, cx);
						}
					},
				))
			}))
	}

	pub(super) fn render_exchange_form(&self, cx: &mut Context<Self>) -> Option<Div> {
		let form = self.profile_form.as_ref()?;
		let content = match form.kind {
			FormKind::Export(scope) => Self::render_export_form(scope, cx),
			FormKind::Import => Self::render_import_form(cx),
			FormKind::Rename | FormKind::Delete => return None,
		};
		Some(
			content
				.flex()
				.flex_none()
				.flex_col()
				.gap_2()
				.px(theme::PANE_PADDING)
				.py_3()
				.border_t_1()
				.border_color(theme::separator())
				.children(render_message(form)),
		)
	}

	fn render_export_form(selected: ExportScope, cx: &mut Context<Self>) -> Div {
		let scopes = EXPORT_SCOPES.map(|(scope, label)| {
			let id = SharedString::from(format!("export-{label}"));
			let content = move |_| div().child(label);
			option_button(id, Role::RadioButton, label, scope == selected, content)
				.on_click(cx.listener(move |settings_window, _, _, cx| {
					if let Some(form) = &mut settings_window.profile_form {
						form.kind = FormKind::Export(scope);
						form.message = None;
					}
					cx.notify();
				}))
		});
		let save = primary_button("export-save", "Save as file").on_click(cx.listener(
			move |settings_window, _, _, _| {
				let target = ExportTarget::File(selected);
				settings_window.request_export(selected, target);
			},
		));
		let copy = button("export-copy", "Copy").on_click(cx.listener(
			move |settings_window, _, _, _| {
				let target = ExportTarget::Clipboard(selected);
				settings_window.request_export(selected, target);
			},
		));
		div()
			.child(muted_text("Profiles to export"))
			.child(options_row().flex_none().children(scopes))
			.child(form_buttons([save, copy]))
	}

	fn render_import_form(cx: &mut Context<Self>) -> Div {
		let open = primary_button("import-open", "Open files")
			.on_click(cx.listener(|_, _, _, cx| Self::open_import_files(cx)));
		let paste = button("import-paste", "Paste").on_click(
			cx.listener(|settings_window, _, _, cx| settings_window.paste_import(cx)),
		);
		div()
			.child(muted_text(
				"Adds exported profiles. If a name is taken, the new profile gets a number.",
			))
			.child(form_buttons([open, paste]))
	}

	fn submit_profile_form(&mut self, cx: &mut Context<Self>) {
		let Some(form) = &self.profile_form else {
			return;
		};
		let action = match (form.kind, &form.name) {
			(FormKind::Rename, Some((field, _))) => {
				Action::RenameProfile { name: field.read(cx).text().to_owned() }
			},
			(FormKind::Delete, _) => Action::DeleteProfile,
			_ => return,
		};
		self.submit(action);
	}

	fn submit(&mut self, action: Action) {
		let number = self.send(action);
		if let Some(form) = &mut self.profile_form {
			form.submitted = Some(number);
			form.message = None;
		}
	}

	/// Returns a failure that no open form shows.
	pub(super) fn follow_reply(
		&mut self,
		last_request: u64,
		reply: Option<Reply>,
		cx: &mut Context<Self>,
	) -> Option<String> {
		let is_answered = self
			.profile_form
			.as_ref()
			.and_then(|form| form.submitted)
			.is_some_and(|submitted| submitted <= last_request);
		if !is_answered {
			return match reply {
				Some(Reply::Failed { message }) => Some(message),
				_ => None,
			};
		}
		let target = self.profile_form.as_mut().and_then(|form| {
			form.submitted = None;
			form.export_target.take()
		});
		match (reply, target) {
			(Some(Reply::Failed { message }), _) => {
				self.show_form_message(message, Tone::Warning);
			},
			(Some(Reply::Imported { report }), _) => {
				let tone =
					if report.imported.is_empty() { Tone::Neutral } else { Tone::Good };
				self.show_form_message(describe_import(&report), tone);
			},
			(Some(Reply::Exported { text }), Some(ExportTarget::File(scope))) => {
				self.save_export(scope, text, cx);
			},
			(Some(Reply::Exported { text }), Some(ExportTarget::Clipboard(scope))) => {
				self.copy_export(scope, text, cx);
			},
			_ => self.profile_form = None,
		}
		None
	}

	fn request_export(&mut self, scope: ExportScope, target: ExportTarget) {
		self.submit(Action::ExportProfiles { scope });
		if let Some(form) = &mut self.profile_form {
			form.export_target = Some(target);
		}
	}

	fn save_export(
		&mut self,
		scope: ExportScope,
		text: String,
		cx: &mut Context<Self>,
	) {
		let suggested_name = match scope {
			ExportScope::Current => format!("{}.json", self.profile_name()),
			ExportScope::All => "Deadeye profiles.json".to_owned(),
		};
		let path =
			cx.prompt_for_new_path(&documents_directory(), Some(&suggested_name));
		cx.spawn(async move |this, cx| {
			let Ok(Ok(Some(path))) = path.await else {
				return;
			};
			let path = with_json_extension(path);
			let name = display_file_name(&path);
			let (text, tone) = match fs::write(&path, text) {
				Ok(()) => (format!("Saved {name}."), Tone::Good),
				Err(error) => (
					format!("Could not save {name}: {error}. Try again."),
					Tone::Warning,
				),
			};
			this.update(cx, |settings_window, cx| {
				settings_window.show_form_message(text, tone);
				cx.notify();
			})
			.ok();
		})
		.detach();
	}

	fn copy_export(
		&mut self,
		scope: ExportScope,
		text: String,
		cx: &mut Context<Self>,
	) {
		cx.write_to_clipboard(ClipboardItem::new_string(text));
		let copied = match scope {
			ExportScope::Current => self.profile_name(),
			ExportScope::All => "all profiles",
		};
		let message = format!("Copied {copied}. Paste it into a file or a message.");
		self.show_form_message(message, Tone::Good);
	}

	fn open_import_files(cx: &mut Context<Self>) {
		let paths = cx.prompt_for_paths(PathPromptOptions {
			files: true,
			directories: false,
			multiple: true,
			prompt: Some("Import".into()),
		});
		cx.spawn(async move |this, cx| {
			let Ok(Ok(Some(paths))) = paths.await else {
				return;
			};
			let sources: Result<Vec<ImportSource>, String> =
				paths.iter().map(|path| read_source(path)).collect();
			this.update(cx, |settings_window, cx| {
				match sources {
					Ok(sources) => {
						settings_window.submit(Action::ImportProfiles { sources });
					},
					Err(error) => {
						settings_window.show_form_message(error, Tone::Warning);
					},
				}
				cx.notify();
			})
			.ok();
		})
		.detach();
	}

	fn paste_import(&mut self, cx: &mut Context<Self>) {
		match cx.read_from_clipboard().and_then(|item| item.text()) {
			Some(text) => {
				let sources = vec![ImportSource { text, file_name: None }];
				self.submit(Action::ImportProfiles { sources });
			},
			None => self.show_form_message(
				"The clipboard holds no text. Copy an export first.".to_owned(),
				Tone::Warning,
			),
		}
		cx.notify();
	}

	/// Another profile must not inherit a form that changes the old one.
	pub(super) fn close_form_of_old_profile(&mut self) {
		self.profile_form
			.take_if(|form| matches!(form.kind, FormKind::Rename | FormKind::Delete));
	}

	fn show_form_message(&mut self, text: String, tone: Tone) {
		if let Some(form) = &mut self.profile_form {
			form.message = Some(FormMessage { text, tone });
		}
	}
}

fn render_message(form: &ProfileForm) -> Option<Div> {
	let message = form.message.as_ref()?;
	Some(toned_text(message.text.clone(), message.tone).w_full())
}

fn form_buttons<const COUNT: usize>(buttons: [Control; COUNT]) -> Div {
	div().flex().flex_wrap().gap_1p5().children(buttons)
}

fn submit_button(label: &'static str, cx: &mut Context<SettingsWindow>) -> Control {
	primary_button("profile-submit", label).on_click(cx.listener(
		|settings_window, _, _, cx| {
			settings_window.submit_profile_form(cx);
		},
	))
}

fn dismiss_button(label: &'static str, cx: &mut Context<SettingsWindow>) -> Control {
	button("profile-dismiss", label).on_click(cx.listener(
		|settings_window, _, _, cx| {
			settings_window.profile_form = None;
			cx.notify();
		},
	))
}

fn read_source(path: &Path) -> Result<ImportSource, String> {
	match fs::read_to_string(path) {
		Ok(text) => Ok(ImportSource {
			text,
			file_name: path.file_stem().map(|stem| stem.to_string_lossy().into_owned()),
		}),
		Err(error) => Err(format!(
			"Could not open {}: {error}. Try again.",
			display_file_name(path)
		)),
	}
}

fn describe_import(report: &ImportReport) -> String {
	let mut sentences = Vec::new();
	if !report.imported.is_empty() {
		sentences.push(format!("Imported {}.", list_names(&report.imported)));
	}
	if !report.unchanged.is_empty() {
		let verb = if report.unchanged.len() == 1 { "has" } else { "have" };
		sentences.push(format!(
			"Skipped {}, which already {verb} the same crosshair.",
			list_names(&report.unchanged)
		));
	}
	sentences.join(" ")
}

fn list_names(names: &[String]) -> String {
	match names {
		[name] => name.clone(),
		[first, second] => format!("{first} and {second}"),
		[first, second, third] => format!("{first}, {second}, and {third}"),
		_ => format!("{} profiles", names.len()),
	}
}

fn documents_directory() -> PathBuf {
	std::env::home_dir().map_or_default(|home| home.join("Documents"))
}

fn with_json_extension(path: PathBuf) -> PathBuf {
	if path.extension().is_some() { path } else { path.with_extension("json") }
}

fn display_file_name(path: &Path) -> String {
	path.file_name().map_or_else(
		|| path.display().to_string(),
		|name| name.to_string_lossy().into_owned(),
	)
}
