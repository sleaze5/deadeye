use crate::crosshair::Crosshair;

const MAX_STEPS: usize = 200;

/// The edits of the selected profile that the user can undo.
#[derive(Debug, Default)]
pub struct History {
	undo: Vec<Crosshair>,
	redo: Vec<Crosshair>,
	is_step_open: bool,
}

impl History {
	/// Edits up to a final one are one step, so that a drag needs one undo.
	pub fn record(&mut self, before: Crosshair, is_final: bool) {
		if !self.is_step_open {
			if self.undo.len() == MAX_STEPS {
				self.undo.remove(0);
			}
			self.undo.push(before);
			self.redo.clear();
		}
		self.is_step_open = !is_final;
	}

	pub fn undo(&mut self, current: Crosshair) -> Option<Crosshair> {
		self.is_step_open = false;
		let previous = self.undo.pop()?;
		self.redo.push(current);
		Some(previous)
	}

	pub fn redo(&mut self, current: Crosshair) -> Option<Crosshair> {
		self.is_step_open = false;
		let next = self.redo.pop()?;
		self.undo.push(current);
		Some(next)
	}

	/// Whether the last edit was not final, such as during a drag.
	pub fn is_step_open(&self) -> bool {
		self.is_step_open
	}

	pub fn can_undo(&self) -> bool {
		!self.undo.is_empty()
	}

	pub fn can_redo(&self) -> bool {
		!self.redo.is_empty()
	}
}
