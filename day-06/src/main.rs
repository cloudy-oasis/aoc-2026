mod light;

use crate::light::Light;

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let lights = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Light>())
		.collect::<Result<Vec<Light>, _>>()?;

	for l in lights {
		println!("{l:?}");
	}

	Ok(())
}
