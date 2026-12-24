use std::fs;
use std::path::{Path, PathBuf};

use deadeye::crosshair::Crosshair;
use deadeye::messages::{Action, ExportScope, ImportSource, Reply};
use deadeye::profiles::{ImportReport, is_default};
use gpui::{
	ClipboardItem, Context, Div, Entity, PathPromptOptions, Subscription, Window, div,
	prelude::*,
};

use super::controls::{
	SelectOption, SelectSetup, Tone, button, card, menu_button, muted_text,
	primary_button, segmented, text_tooltip, title, toned_text,
};
use super::keyboard::Control;
use super::text_field::{TextField, TextFieldEvent};
use super::{SelectId, SettingsWindow};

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

/// The actions in the menu of the profile.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ProfileCommand {
	Rename,
	Duplicate,
	Import,
	Export,
	Reset,
	Delete,
}

impl ProfileCommand {
	const ALL: [Self; 6] = [
		Self::Rename,
		Self::Duplicate,
		Self::Import,
		Self::Export,
		Self::Reset,
		Self::Delete,
	];

	fn label(self) -> &'static str {
		match self {
			Self::Rename => "Rename profile",
			Self::Duplicate => "Duplicate profile",
			Self::Import => "Import profiles",
			Self::Export => "Export profiles",
			Self::Reset => "Reset crosshair",
			Self::Delete => "Delete profile",
		}
	}
}

impl SettingsWindow {
	/// The name of the profile with its menu, and the form of a chosen action.
	pub(super) fn render_profile(
		&self,
		window: &Window,
		cx: &mut Context<Self>,
	) -> Vec<Div> {
		let name = self.profile_name().to_owned();
		let header = div()
			.flex()
			.flex_none()
			.items_center()
			.gap_3()
			.pb_1()
			.child(title(name.clone()).tooltip(text_tooltip(name)))
			.child(self.render_profile_menu(window, cx));
		let form = self.profile_form.as_ref();
		std::iter::once(header)
			.chain(form.map(|form| self.render_profile_form(form, cx)))
			.collect()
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
			}
		});
		let setup = SelectSetup {
			id: "profile-menu".into(),
			label: "Profile actions",
			selected_label: "".into(),
			selected_index: None,
			options: options.into(),
			open_menu: self.open_menu_of(SelectId::ProfileMenu),
		};
		menu_button(
			setup,
			|settings_window: &mut Self, event, window, cx| {
				if let Some(index) = settings_window.follow_select_event(
					SelectId::ProfileMenu,
					event,
					window,
					cx,
				) {
					let command = ProfileCommand::ALL[index];
					settings_window.run_profile_command(command, window, cx);
				}
			},
			window,
			cx,
		)
	}

	fn run_profile_command(
		&mut self,
		command: ProfileCommand,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let form = match command {
			ProfileCommand::Rename => FormKind::Rename,
			ProfileCommand::Import => FormKind::Import,
			ProfileCommand::Export => FormKind::Export(ExportScope::Current),
			ProfileCommand::Delete => FormKind::Delete,
			ProfileCommand::Duplicate => {
				self.send(Action::DuplicateProfile);
				return;
			},
			ProfileCommand::Reset => {
				self.edit_crosshair(Crosshair::default(), true, cx);
				return;
			},
		};
		self.open_profile_form(form, window, cx);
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
			FormKind::Export(scope) => Self::render_export_form(scope, cx),
			FormKind::Import => render_import_form(cx),
			FormKind::Rename => {
				let input = form.name.as_ref().map(|(field, _)| field.clone());
				card().children(input).child(form_buttons([
					submit_button("Rename profile", cx),
					dismiss_button("Cancel", cx),
				]))
			},
			FormKind::Delete => card()
				.child(format!("Delete {}? You cannot undo it.", self.profile_name()))
				.child(form_buttons([
					submit_button("Delete profile", cx),
					dismiss_button("Cancel", cx),
				])),
		};
		content.children(
			form.message
				.as_ref()
				.map(|message| toned_text(message.text.clone(), message.tone)),
		)
	}

	fn render_export_form(scope: ExportScope, cx: &mut Context<Self>) -> Div {
		let selected = EXPORT_SCOPES
			.iter()
			.position(|option| *option == scope)
			.unwrap_or_default();
		let scopes = segmented(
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
		);
		let save = primary_button("export-save", "Save as file").on_click(cx.listener(
			move |settings_window, _, _, _| {
				settings_window.request_export(scope, ExportTarget::File(scope));
			},
		));
		let copy = button("export-copy", "Copy").on_click(cx.listener(
			move |settings_window, _, _, _| {
				settings_window.request_export(scope, ExportTarget::Clipboard(scope));
			},
		));
		card()
			.child(scopes)
			.child(muted_text("Import the file or the copied text on any computer."))
			.child(form_buttons([save, copy, dismiss_button("Close", cx)]))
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

fn render_import_form(cx: &mut Context<SettingsWindow>) -> Div {
	let open = primary_button("import-open", "Open files")
		.on_click(cx.listener(|_, _, _, cx| SettingsWindow::open_import_files(cx)));
	let paste = button("import-paste", "Paste").on_click(
		cx.listener(|settings_window, _, _, cx| settings_window.paste_import(cx)),
	);
	card()
		.child(muted_text(
			"Adds exported profiles. If a name is taken, the new profile gets a number.",
		))
		.child(form_buttons([open, paste, dismiss_button("Close", cx)]))
}

fn form_buttons<const COUNT: usize>(buttons: [Control; COUNT]) -> Div {
	div().flex().flex_wrap().gap_2().children(buttons)
}

fn submit_button(label: &'static str, cx: &mut Context<SettingsWindow>) -> Control {
	primary_button("profile-submit", label).on_click(cx.listener(
		|settings_window, _, _, cx| {
			settings_window.submit_profile_form(cx);
		},
	))
}

/// A form whose result stays visible says Close, because nothing is left to cancel.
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
