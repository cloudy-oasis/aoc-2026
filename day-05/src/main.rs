mod button;
mod cache;

use button::Button;
use cache::DynCache;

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

	// we don't care about pressing fewer than three buttons as this is
	// equivalent to starting the sequence with, e.g., backspace (which does
	// nothing with 0)
	let three_button_count: usize = buttons
		.iter()
		.cartesian_product(buttons.iter())
		.cartesian_product(buttons.iter())
		.map(|((x, y), z)| [*x, *y, *z].into_iter().fold(0, Button::apply_to_unbounded))
		.sorted()
		.dedup()
		.sum();

	println!("{three_button_count}");

	let bounded_infinite_count: usize = DynCache::build(&buttons)
		.into_set()
		.into_iter()
		.sum();

	println!("{bounded_infinite_count}");

	Ok(())
}
