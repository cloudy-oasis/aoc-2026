#![feature(const_convert)]
#![feature(const_result_trait_fn)]
#![feature(const_trait_impl)]
#![feature(const_try)]

mod geometry;
mod solve;

use solve::{rotated_squares, squares};

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let trees: Vec<Vec<bool>> = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| {
			l.bytes()
				.map(|c| match c {
					b'.' => false,
					b'#' => true,
					_ => panic!("invalid char in input"),
				})
				.collect()
		})
		.collect();

	let tree_slices: Vec<&[bool]> = trees.iter().map(|l| l.as_slice()).collect();

	let squares = squares(&tree_slices).count();
	println!("{squares}");

	let rotated_squares = rotated_squares(&tree_slices).count();
	println!("{}", rotated_squares);

	Ok(())
}
