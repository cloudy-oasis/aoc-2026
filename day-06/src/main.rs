mod light;
mod adj_map;

use crate::light::Light;
use crate::adj_map::AdjMap;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let lights: AdjMap = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Light>().unwrap())
		.collect();

	println!("{lights:?}");

	Ok(())
}
