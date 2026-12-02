mod waypoint;

use waypoint::{maximize_len, run, Waypoint};

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let mut program: Vec<Waypoint> = stdin()
		.lines()
		.map(|l| l.unwrap())
		.next()
		.ok_or("no program in input")?
		.chars()
		.map(Waypoint::try_from)
		.collect::<Result<_, _>>()?;

	let len = run(&program);
	println!("{len}");

	maximize_len(&mut program);
	let maximized_len = run(&program);
	println!("{maximized_len}");

	Ok(())
}
