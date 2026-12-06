mod adj_map;
mod light;

use adj_map::AdjMap;
use light::Light;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let lights: AdjMap = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Light>().unwrap())
		.collect();

	let corners = lights.corners()
		.expect("invalid input: not exactly 4 corners");

	println!("{corners:?}");

	Ok(())
}
