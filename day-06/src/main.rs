mod adj_map;
mod light;
mod nav_map;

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

	let corner_navs = lights.corners()
		.expect("invalid input: not exactly 4 corners")
		.map(|corner| lights.nav_from(corner).unwrap());

	Ok(())
}
