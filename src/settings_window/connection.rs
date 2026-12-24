use std::io::{self, BufReader};
use std::thread;

use async_channel::{Receiver, unbounded};
use deadeye::messages::{Action, Notification, Request, read_messages, write_message};

/// The pipes to the main process.
#[derive(Default)]
pub struct Connection {
	last_request: u64,
}

impl Connection {
	/// Returns the number of the request. If the main process is gone, the end of
	/// [`listen`] closes the window.
	pub fn send(&mut self, action: Action) -> u64 {
		self.last_request += 1;
		let request = Request { number: self.last_request, action };
		let _ = write_message(io::stdout().lock(), &request);
		self.last_request
	}

	pub fn last_request(&self) -> u64 {
		self.last_request
	}
}

/// Ends when the main process closes its side of the pipe.
pub fn listen() -> Receiver<Notification> {
	let (sender, receiver) = unbounded();
	thread::spawn(move || {
		for notification in read_messages(BufReader::new(io::stdin())) {
			if sender.send_blocking(notification).is_err() {
				break;
			}
		}
	});
	receiver
}
