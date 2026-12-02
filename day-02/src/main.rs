mod waypoint;

use waypoint::Waypoint::{self, *};

use std::error::Error;
use std::io::stdin;

fn main() -> Result<(), Box<dyn Error>> {
	let mut waypoints = [Red, Orange, Yellow, Green, Blue, Violet]
		.into_iter()
		.cycle()
		.enumerate()
		.skip(1);

	let program: Vec<Waypoint> = stdin()
		.lines()
		.map(|l| l.unwrap())
		.next()
		.ok_or("no program in input")?
		.chars()
		.map(Waypoint::try_from)
		.collect::<Result<_, _>>()?;

	for op in program {
		waypoints
			.find(|(_, i)| *i == op)
			.expect("infinite iter that contains all items");
	}

	println!("{}", waypoints.next().expect("infinite iter").0 - 1);

	Ok(())
}
