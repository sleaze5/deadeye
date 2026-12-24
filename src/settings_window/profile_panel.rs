use std::fs;
use std::path::{Path, PathBuf};

use deadeye::messages::{Action, ExportScope, ImportSource, Reply};
use deadeye::profiles::{ImportReport, is_default};
use gpui::{
	AnyElement, ClipboardItem, Context, Div, Entity, PathPromptOptions, Subscription,
	Window, div, prelude::*,
};

use super::controls::{
	Panel, SelectOption, SelectSetup, Tone, button, card_title, disabled_button,
	muted_text, profile_bar, segmented, select, toned_text,
};
use super::text_field::{TextField, TextFieldEvent};
use super::{SelectId, SettingsWindow, icons, theme};

const EXPORT_SCOPES: [ExportScope; 2] = [ExportScope::Current, ExportScope::All];
const EXPORT_SCOPE_LABELS: [&str; 2] = ["This profile", "All profiles"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum FormKind {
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
	pub(super) fn render_profile(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Panel {
		let form_button = |id: &'static str, label: &'static str, kind: FormKind| {
			button(id, label).on_click(cx.listener(
				move |settings_window, _, window, cx| {
					settings_window.open_profile_form(kind, window, cx);
				},
			))
		};
		let is_default = is_default(self.profile_name());
		let actions = div()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(button("profile-create", "Create").on_click(cx.listener(
				|settings_window, _, _, _| {
					settings_window.send(Action::CreateProfile);
				},
			)))
			.child(button("profile-duplicate", "Duplicate").on_click(cx.listener(
				|settings_window, _, _, _| {
					settings_window.send(Action::DuplicateProfile);
				},
			)))
			.child(if is_default {
				disabled_button(
					"profile-rename-disabled",
					"Rename",
					"The default profile keeps its name",
				)
				.into_any_element()
			} else {
				form_button("profile-rename", "Rename", FormKind::Rename)
					.into_any_element()
			})
			.child(if is_default {
				disabled_button(
					"profile-delete-disabled",
					"Delete",
					"The default profile cannot be deleted",
				)
				.into_any_element()
			} else {
				form_button("profile-delete", "Delete", FormKind::Delete)
					.into_any_element()
			})
			.child(div().w_px().h_4().mx_1().bg(theme::control_border()))
			.child(form_button("profile-import", "Import", FormKind::Import))
			.child(form_button(
				"profile-export",
				"Export",
				FormKind::Export(ExportScope::Current),
			));
		let header = div()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_x_4()
			.gap_y_2()
			.min_h(theme::PANEL_HEADER_HEIGHT)
			.py_1()
			.child(
				div()
					.flex()
					.items_center()
					.gap_3()
					.child(card_title(&self.icon_font, icons::PROFILE, "Profile"))
					.child(
						div()
							.w(theme::PROFILE_WIDTH)
							.child(self.render_profile_select(window, cx)),
					),
			)
			.child(actions);
		let panel = profile_bar(header);
		match &self.profile_form {
			Some(form) => panel.child(self.render_profile_form(form, cx)),
			None => panel,
		}
	}

	fn render_profile_select(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let names = self.state.profile_names.clone();
		let current = self.profile_name();
		let setup = SelectSetup {
			id: "profile-select".into(),
			label: "Profile",
			selected_label: current.to_owned().into(),
			selected_index: names.iter().position(|name| name == current),
			options: names
				.iter()
				.map(|name| SelectOption {
					label: name.clone().into(),
					..SelectOption::default()
				})
				.collect(),
			open_menu: self.open_menu_of(SelectId::Profile),
			icon_font: self.icon_font.clone(),
		};
		select(
			setup,
			move |settings_window: &mut Self, event, window, cx| {
				if let Some(index) = settings_window.follow_select_event(
					SelectId::Profile,
					event,
					window,
					cx,
				) {
					let name = names[index].clone();
					settings_window.send(Action::SelectProfile { name });
				}
			},
			window,
			cx,
		)
	}

	fn open_profile_form(
		&mut self,
		kind: FormKind,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let name = matches!(kind, FormKind::Rename).then(|| {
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

	fn render_profile_form(&self, form: &ProfileForm, cx: &mut Context<Self>) -> Div {
		let content = match form.kind {
			FormKind::Export(scope) => self.render_export_form(scope, cx),
			FormKind::Import => render_import_form(cx),
			FormKind::Rename => {
				let input = form.name.as_ref().map(|(field, _)| field.clone());
				form_row()
					.children(
						input.map(|input| div().w(theme::PROFILE_WIDTH).child(input)),
					)
					.child(submit_button("Rename profile", cx))
					.child(cancel_button(cx))
			},
			FormKind::Delete => form_row()
				.child(submit_button("Delete profile", cx))
				.child(cancel_button(cx))
				.child(muted_text(format!(
					"Deletes {}. You cannot undo it.",
					self.profile_name()
				))),
		};
		div().flex().flex_col().gap_2().child(content).children(
			form.message
				.as_ref()
				.map(|message| toned_text(message.text.clone(), message.tone)),
		)
	}

	fn render_export_form(&self, scope: ExportScope, cx: &mut Context<Self>) -> Div {
		let explanation = match scope {
			ExportScope::Current => format!(
				"Saves {} as JSON, which this app imports on any computer.",
				self.profile_name()
			),
			ExportScope::All => format!(
				"Saves all {} profiles as one JSON file, such as for a backup.",
				self.state.profile_names.len()
			),
		};
		let selected = EXPORT_SCOPES
			.iter()
			.position(|option| *option == scope)
			.unwrap_or_default();
		form_row()
			.child(segmented(
				"export-scope",
				"Profiles to export",
				&EXPORT_SCOPE_LABELS,
				selected,
				|settings_window: &mut Self, index, cx| {
					if let Some(form) = &mut settings_window.profile_form {
						form.kind = FormKind::Export(EXPORT_SCOPES[index]);
						form.message = None;
					}
					cx.notify();
				},
				cx,
			))
			.child(button("export-save", "Save as file").on_click(cx.listener(
				move |settings_window, _, _, _| {
					settings_window.request_export(scope, ExportTarget::File(scope));
				},
			)))
			.child(button("export-copy", "Copy as JSON").on_click(cx.listener(
				move |settings_window, _, _, _| {
					settings_window
						.request_export(scope, ExportTarget::Clipboard(scope));
				},
			)))
			.child(cancel_button(cx))
			.child(muted_text(explanation))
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
		let message =
			format!("Copied {copied} as JSON. Paste it into a file or a message.");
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
				"The clipboard holds no text. Copy the JSON of an export first."
					.to_owned(),
				Tone::Warning,
			),
		}
		cx.notify();
	}

	fn show_form_message(&mut self, text: String, tone: Tone) {
		if let Some(form) = &mut self.profile_form {
			form.message = Some(FormMessage { text, tone });
		}
	}
}

fn render_import_form(cx: &mut Context<SettingsWindow>) -> Div {
	form_row()
		.child(
			button("import-open", "Open files")
				.on_click(cx.listener(|_, _, _, cx| SettingsWindow::open_import_files(cx))),
		)
		.child(button("import-paste", "Paste JSON").on_click(cx.listener(
			|settings_window, _, _, cx| settings_window.paste_import(cx),
		)))
		.child(cancel_button(cx))
		.child(muted_text(
			"Adds the profiles of an export. A taken name gets a number, and a profile with the same crosshair is skipped.",
		))
}

fn form_row() -> Div {
	div().flex().flex_wrap().items_center().gap_2()
}

fn submit_button(
	label: &'static str,
	cx: &mut Context<SettingsWindow>,
) -> impl IntoElement + use<> {
	button("profile-submit", label).on_click(cx.listener(
		|settings_window, _, _, cx| {
			settings_window.submit_profile_form(cx);
		},
	))
}

fn cancel_button(cx: &mut Context<SettingsWindow>) -> impl IntoElement + use<> {
	button("profile-cancel", "Cancel").on_click(cx.listener(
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
