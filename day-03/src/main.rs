mod geometry;
mod solve;

use solve::squares;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let trees: Vec<Vec<bool>> = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| {
			l
				.bytes()
				.map(|c| match c {
					b'.' => false,
					b'#' => true,
					_ => panic!("invalid char in input"),
				})
				.collect()
		})
		.collect();

	let tree_slices: Vec<&[bool]> = trees.iter().map(|l| l.as_slice()).collect();

	let solution = squares(&tree_slices).count();

	println!("{solution}");

	Ok(())
}
