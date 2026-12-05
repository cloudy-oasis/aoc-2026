mod button;

use button::Button;

use std::error::Error;
use std::io::stdin;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn Error>> {
	let buttons: Vec<Button> = stdin()
		.lines()
		.map(Result::unwrap)
		.next()
		.expect("no buttons in input")
		.split_whitespace()
		.map(Button::from_str)
		.collect::<Result<_, _>>()?;

	dbg!(&buttons);

	dbg!(buttons
		.iter()
		.copied()
		.fold(0, Button::apply_to));

	Ok(())
}
