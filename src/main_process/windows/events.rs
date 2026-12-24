use std::cell::OnceCell;
use std::sync::mpsc::{self, Receiver, Sender};

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_APP};

use super::tray_menu::MenuEvent;
use crate::main_process::settings_process::SettingsEvent;

const WAKE_MESSAGE: u32 = WM_APP;

pub enum Event {
	SettingsRequested,
	MenuRequested(POINT),
	Menu(MenuEvent),
	ShortcutPressed(i32),
	MonitorsChanged,
	AutosaveDue,
	Settings(SettingsEvent),
	/// Windows is about to end the session.
	SessionEnding,
	ExitRequested,
}

/// Passes events to the message loop, which wakes up for each one.
#[derive(Clone)]
pub struct EventSender {
	sender: Sender<Event>,
	thread_id: u32,
}

impl EventSender {
	pub fn send(&self, event: Event) {
		// The queue closes only when the process ends.
		let _ = self.sender.send(event);
		// SAFETY: The values are plain, and a message for an ended thread only fails.
		unsafe { PostThreadMessageW(self.thread_id, WAKE_MESSAGE, 0, 0) };
	}
}

thread_local! {
	static SENDER: OnceCell<EventSender> = const { OnceCell::new() };
}

/// Makes [`push`] work on this thread, which must run the message loop.
pub fn create_queue() -> (EventSender, Receiver<Event>) {
	let (sender, receiver) = mpsc::channel();
	// SAFETY: The call has no preconditions.
	let sender = EventSender { sender, thread_id: unsafe { GetCurrentThreadId() } };
	SENDER.with(|slot| slot.set(sender.clone()).ok());
	(sender, receiver)
}

/// Windows can call a window procedure during any other call, so the procedures only
/// queue what happened.
pub fn push(event: Event) {
	SENDER.with(|sender| {
		if let Some(sender) = sender.get() {
			sender.send(event);
		}
	});
}
