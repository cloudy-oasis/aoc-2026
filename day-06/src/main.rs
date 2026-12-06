mod adj_map;
mod light;
mod map;
mod nav_map;

use adj_map::AdjMap;
use light::Light;
use map::Node;

use std::error::Error;
use std::io::stdin;

use itertools::{Itertools, izip};

fn main() -> Result<(), Box<dyn Error>> {
	let lights: AdjMap = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Light>().unwrap())
		.collect();

	let [corner_nav_a, corner_nav_b, corner_nav_c, corner_nav_d]: [Vec<(Node, usize)>; 4] = lights
		.corners()
		.expect("invalid input: not exactly 4 corners")
		.map(|corner| lights.nav_from(corner).unwrap())
		.map(|navmap| navmap.into_hashmap().into_iter().sorted().collect());

	let [center] = izip!(corner_nav_a, corner_nav_b, corner_nav_c, corner_nav_d)
		.map(|((a_n, a_d), (b_n, b_d), (c_n, c_d), (d_n, d_d))| {
			assert!(
				a_n == b_n && b_n == c_n && c_n == d_n,
				"corner navmaps have different nodes despite being sorted, but the input should be strongly connected",
			);

			(a_n, [a_d, b_d, c_d, d_d])
		})
		.filter(|(_, [a, b, c, d])| a == b && b == c && c == d)
		.map(|(n, _)| n)
		.collect_array()
		.expect("not exactly one center in the input");

	println!("{}", center.0);

	Ok(())
}
