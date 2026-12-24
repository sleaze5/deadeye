use deadeye::settings::{ShortcutAction, Shortcuts};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
	MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
};

/// The global shortcuts. Windows wakes the app only for a registered shortcut, so they
/// cost nothing while the user plays.
pub struct RegisteredShortcuts {
	window: HWND,
	wanted: Shortcuts,
	refused: Vec<ShortcutAction>,
	is_paused: bool,
}

impl RegisteredShortcuts {
	/// The window gets a `WM_HOTKEY` message for each press.
	pub fn new(window: HWND) -> Self {
		Self {
			window,
			wanted: Shortcuts::default(),
			refused: Vec::new(),
			is_paused: false,
		}
	}

	pub fn refused(&self) -> &[ShortcutAction] {
		&self.refused
	}

	pub fn follow(&mut self, shortcuts: &Shortcuts) {
		if self.wanted == *shortcuts {
			return;
		}
		self.unregister();
		self.wanted = shortcuts.clone();
		self.register();
	}

	pub fn pause(&mut self, is_paused: bool) {
		if self.is_paused == is_paused {
			return;
		}
		self.unregister();
		self.is_paused = is_paused;
		self.register();
	}

	fn register(&mut self) {
		if self.is_paused {
			return;
		}
		self.refused = ShortcutAction::ALL
			.into_iter()
			.filter(|action| {
				let Some(shortcut) = self.wanted.get(*action) else {
					return false;
				};
				let modifiers = shortcut.modifiers().flags() | MOD_NOREPEAT;
				let key = u32::from(shortcut.virtual_key());
				// SAFETY: The window belongs to this thread.
				let is_registered = unsafe {
					RegisterHotKey(self.window, identifier_of(*action), modifiers, key)
				} != 0;
				!is_registered
			})
			.collect();
	}

	fn unregister(&mut self) {
		for action in ShortcutAction::ALL {
			// SAFETY: The window belongs to this thread. An unused identifier only
			// fails.
			unsafe { UnregisterHotKey(self.window, identifier_of(action)) };
		}
	}
}

fn identifier_of(action: ShortcutAction) -> i32 {
	match action {
		ShortcutAction::ShowOrHide => 1,
		ShortcutAction::NextProfile => 2,
	}
}

pub fn action_of(identifier: i32) -> Option<ShortcutAction> {
	ShortcutAction::ALL.into_iter().find(|action| identifier_of(*action) == identifier)
}
