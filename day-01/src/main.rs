use std::error::Error;
use std::io::stdin;

use itertools::Itertools;

fn main() -> Result<(), Box<dyn Error>> {
	let counts: Vec<(usize, usize)> = stdin()
		.lines()
		.map(|l| l.unwrap())
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<usize>().unwrap())
		.counts()
		.into_iter()
		.sorted_by(|(_, lhs), (_, rhs)| Ord::cmp(lhs, rhs).reverse())
		.collect();

	let most_common: usize = counts.iter().map(|(n, _)| n).take(3).product();
	let least_common: usize = counts.iter().rev().map(|(n, _)| n).take(3).product();

	println!("{most_common}");
	println!("{least_common}");

	Ok(())
}
