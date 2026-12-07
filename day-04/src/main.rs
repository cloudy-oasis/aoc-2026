mod color;
mod subseq;

use color::PartialColor;
use subseq::shortest_repeating_subseq;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let labels: Vec<Vec<PartialColor>> = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| {
			l.chars()
				.map(|c| c.try_into().expect("error while parsing line"))
				.collect()
		})
		.collect();

	let instructions: usize = labels
		.iter()
		.map(|l| shortest_repeating_subseq(l).len())
		.sum();
	println!("{instructions}");

	let label: Vec<PartialColor> = labels.into_iter().flatten().collect();

	let instructions: usize = shortest_repeating_subseq(&label).len();
	println!("{instructions}");

	Ok(())
}
