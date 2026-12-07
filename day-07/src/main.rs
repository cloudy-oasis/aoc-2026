mod location;
mod map;

use map::LocationCache;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let map: LocationCache = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse().unwrap())
		.collect();

	println!("{}", map.resolve("SHOVEL".parse()?)?);

	Ok(())
}
