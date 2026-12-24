use deadeye::crosshair::{Color, InvalidColor};
use deadeye::messages::{Action, Request, read_messages, write_message};

#[test]
fn messages_arrive_in_order() {
	let requests = [
		Request {
			number: 1,
			action: Action::SelectProfile { name: "a\nb".to_owned() },
		},
		Request { number: 2, action: Action::DeleteProfile },
	];
	let mut pipe = Vec::new();
	write_message(&mut pipe, &requests[0]).unwrap();
	pipe.extend(b"not a message\n");
	write_message(&mut pipe, &requests[1]).unwrap();
	let received: Vec<Request> = read_messages(pipe.as_slice()).collect();
	assert_eq!(received, requests);
}

#[test]
fn a_color_accepts_the_forms_that_users_paste() {
	let green = Color::new(0x00, 0xFF, 0x7F);
	for text in ["#00FF7F", "00ff7f", "  #00ff7F "] {
		assert_eq!(text.parse(), Ok(green), "{text:?}");
	}
	for text in ["", "#", "#00FF7", "#00FF7F00", "#GG0000", "+0FF7F"] {
		assert_eq!(text.parse::<Color>(), Err(InvalidColor), "{text:?}");
	}
	assert_eq!(green.to_string(), "#00FF7F");
}
