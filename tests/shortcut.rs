use deadeye::settings::{ShortcutAction, Shortcuts};
use deadeye::shortcut::{Shortcut, ShortcutError, ShortcutModifiers};

fn parse(text: &str) -> Result<Shortcut, ShortcutError> {
	Shortcut::try_from(text.to_owned())
}

#[test]
fn a_shortcut_keeps_its_text() {
	for text in ["Ctrl+Shift+X", "Alt+Page Up", "F9", "Pause", "Win+1"] {
		assert_eq!(parse(text).unwrap().to_string(), text);
	}
}

#[test]
fn a_shortcut_has_the_codes_of_windows() {
	let shortcut = parse("Ctrl+Alt+F5").unwrap();
	assert_eq!(shortcut.virtual_key(), 0x74);
	assert_eq!(shortcut.modifiers().flags(), 0x1 | 0x2);
}

#[test]
fn a_key_for_typing_needs_a_modifier() {
	assert_eq!(parse("X"), Err(ShortcutError::NeedsModifier));
	assert_eq!(parse("Shift+X"), Err(ShortcutError::NeedsModifier));
	let modifiers = ShortcutModifiers { control: true, ..Default::default() };
	assert_eq!(Shortcut::new(modifiers, "å"), Err(ShortcutError::UnknownKey));
}

#[test]
fn a_shortcut_runs_one_action() {
	let mut shortcuts = Shortcuts::default();
	shortcuts.set(ShortcutAction::ShowOrHide, Some(parse("F9").unwrap()));
	shortcuts.set(ShortcutAction::NextProfile, Some(parse("F9").unwrap()));
	assert_eq!(shortcuts.show_or_hide, None);
	assert_eq!(shortcuts.next_profile, Some(parse("F9").unwrap()));
}
