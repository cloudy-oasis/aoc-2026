mod button;

use button::Button;

use std::collections::HashSet;
use std::error::Error;
use std::io::stdin;
use std::str::FromStr;

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
	let buttons: Vec<Button> = stdin()
		.lines()
		.map(Result::unwrap)
		.next()
		.expect("no buttons in input")
		.split_whitespace()
		.map(Button::from_str)
		.collect::<Result<_, _>>()?;

	let count: usize = buttons
		.iter()
		.cartesian_product(buttons.iter())
		.cartesian_product(buttons.iter())
		.map(|((x, y), z)| [*x, *y, *z].into_iter().fold(0, Button::apply_to))
		.collect::<HashSet<usize>>()
		.into_iter()
		.sum();

	println!("{count}");

	Ok(())
}
