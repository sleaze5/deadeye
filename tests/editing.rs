use deadeye::crosshair::{Bars, Color, Crosshair};
use deadeye::history::History;
use deadeye::hsv::Hsv;

fn crosshair_with_gap(gap_px: i32) -> Crosshair {
	Crosshair { bars: Bars { gap_px, ..Bars::default() }, ..Crosshair::default() }
}

#[test]
fn a_drag_is_one_step() {
	let mut history = History::default();
	history.record(crosshair_with_gap(1), false);
	history.record(crosshair_with_gap(2), false);
	history.record(crosshair_with_gap(3), true);
	assert_eq!(history.undo(crosshair_with_gap(4)), Some(crosshair_with_gap(1)));
	assert!(!history.can_undo());
	assert_eq!(history.redo(crosshair_with_gap(1)), Some(crosshair_with_gap(4)));
	assert!(history.can_undo());
	assert!(!history.can_redo());
}

#[test]
fn a_new_edit_drops_the_undone_steps() {
	let mut history = History::default();
	history.record(crosshair_with_gap(1), true);
	history.undo(crosshair_with_gap(2));
	history.record(crosshair_with_gap(1), true);
	assert!(!history.can_redo());
	assert_eq!(history.undo(crosshair_with_gap(5)), Some(crosshair_with_gap(1)));
}

#[test]
fn the_color_picker_shows_known_colors() {
	for (color, hue_degrees, saturation, value) in [
		(Color::new(0xFF, 0x00, 0x00), 0.0, 1.0, 1.0),
		(Color::new(0x00, 0xFF, 0x00), 120.0, 1.0, 1.0),
		(Color::new(0x00, 0x00, 0xFF), 240.0, 1.0, 1.0),
		(Color::new(0xFF, 0x00, 0xFF), 300.0, 1.0, 1.0),
		(Color::WHITE, 0.0, 0.0, 1.0),
		(Color::BLACK, 0.0, 0.0, 0.0),
	] {
		assert_eq!(Hsv::from(color), Hsv { hue_degrees, saturation, value }, "{color}");
	}
}

#[test]
fn the_color_picker_keeps_every_color() {
	for red in (0..=255).step_by(15) {
		for green in (0..=255).step_by(17) {
			for blue in (0..=255).step_by(5) {
				let color = Color::new(red, green, blue);
				assert_eq!(Color::from(Hsv::from(color)), color);
			}
		}
	}
}
