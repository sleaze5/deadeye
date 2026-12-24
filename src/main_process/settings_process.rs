use std::io::{self, BufReader};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::{env, thread};

use deadeye::controller::{Controller, System};
use deadeye::logging;
use deadeye::messages::{
	Action, Notification, Reply, Request, read_messages, write_message,
};

use crate::SETTINGS_ARGUMENT;

pub enum SettingsEvent {
	Requested(Request),
	Closed,
}

/// The process of the open settings window. It holds the graphics memory, which
/// Windows takes back when the user closes the window.
pub struct SettingsProcess {
	child: Child,
	notifications: Sender<Notification>,
	last_request: u64,
}

impl SettingsProcess {
	/// Calls `on_event` in another thread for each message of the window, and once
	/// when the window is closed.
	pub fn start(
		on_event: impl Fn(SettingsEvent) + Send + 'static,
	) -> io::Result<Self> {
		let mut child = Command::new(env::current_exe()?)
			.arg(SETTINGS_ARGUMENT)
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.spawn()?;
		let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take())
		else {
			return Err(io::ErrorKind::BrokenPipe.into());
		};
		let (notifications, queue) = mpsc::channel();
		// A window that does not respond must not block the crosshair.
		thread::spawn(move || write_notifications(input, &queue));
		thread::spawn(move || {
			for request in read_messages(BufReader::new(output)) {
				on_event(SettingsEvent::Requested(request));
			}
			on_event(SettingsEvent::Closed);
		});
		Ok(Self { child, notifications, last_request: 0 })
	}

	#[cfg(windows)]
	pub fn id(&self) -> u32 {
		self.child.id()
	}

	/// Applies the request and answers with the new state.
	pub fn follow_request<S: System>(
		&mut self,
		request: Request,
		controller: &mut Controller<S>,
	) {
		self.last_request = request.number;
		// The window already shows its edit, and the next save answers it.
		let is_edit = matches!(request.action, Action::EditCrosshair { .. });
		let reply = controller.apply(request.action);
		if !is_edit {
			self.send_state(controller, reply);
		}
	}

	pub fn send_state<S: System>(
		&self,
		controller: &Controller<S>,
		reply: Option<Reply>,
	) {
		let state = Box::new(controller.state(self.last_request));
		self.send(Notification::StateChanged { state, reply });
	}

	/// If the window is closed, its end event follows.
	pub fn send(&self, notification: Notification) {
		let _ = self.notifications.send(notification);
	}

	/// Closes the window if it is still open, and waits for the process. Returns
	/// `false` when it failed.
	pub fn finish(mut self) -> bool {
		// The window closes when no more notifications can come.
		drop(self.notifications);
		match self.child.wait() {
			Ok(status) if status.success() => return true,
			Ok(status) => {
				logging::write("the settings window failed", &[("status", &status)]);
			},
			Err(error) => {
				logging::write("could not wait for the window", &[("error", &error)]);
			},
		}
		false
	}
}

fn write_notifications(mut input: ChildStdin, queue: &Receiver<Notification>) {
	for notification in queue {
		if write_message(&mut input, &notification).is_err() {
			break;
		}
	}
}
