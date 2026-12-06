mod adj_map;
mod grid;
mod light;
mod map;
mod nav_map;

use adj_map::AdjMap;
use grid::Grid;
use light::Light;
use map::Node;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let lights: AdjMap = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Light>().unwrap())
		.collect();

	let grid = Grid::try_from(&lights)?;
	let center_coords = {
		let (y, x) = grid.dims();
		(y / 2, x / 2)
	};
	let center_node = grid.index(center_coords).expect("center coords should be valid");
	println!("{}", center_node.0);

	println!("{grid}");

	Ok(())
}
