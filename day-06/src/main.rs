mod adj_map;
mod grid;
mod light;
mod map;
mod nav_map;

use adj_map::AdjMap;
use grid::GridOrientations;
use light::Light;
use map::Node;

use std::error::Error;
use std::io::stdin;

use itertools::Itertools;

const P2_KNOWN_NODES: &[(Node, (usize, usize))] = &[
	(Node(1), (47, 30)),
	(Node(2), (29, 59)),
	(Node(3), (56, 35)),
];

fn main() -> Result<(), Box<dyn Error>> {
	let lights: AdjMap = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Light>().unwrap())
		.collect();

	// we build the p2_grid first and reuse it for part 1
	let [(grid, diff)] = GridOrientations::from_known_pos(&lights, P2_KNOWN_NODES)
		.expect("grid should be a rectangle")
		.collect_array()
		.expect("TODO");

	println!("{:?}", grid.find(Node(1)).unwrap());
	println!("{:?}", grid.find(Node(2)).unwrap());
	println!("{:?}", grid.find(Node(3)).unwrap());
	println!("{:?}", grid.find(Node(2026)).unwrap());

	let center_node = grid
		.index({
			let (y, x) = grid.dims();
			(y / 2, x / 2)
		})
		.expect("center coords should be in the grid");
	println!("{}", center_node.0);

	let coords_2026 = grid.find(Node(2026)).expect("node 2026 should be in input");
	println!("{},{}", coords_2026.0 as isize + diff.0, coords_2026.1 as isize + diff.1);

	Ok(())
}
