mod location;

use location::Location;

use std::error::Error;
use std::io::stdin;

use cpl::math::equation::{SimpleLinEq, SysLinEq};

fn main() -> Result<(), Box<dyn Error>> {
	let strs: Vec<Location> = stdin()
		.lines()
		.map(Result::unwrap)
		.take_while(|l| !l.is_empty())
		.map(|l| l.parse::<Location>().unwrap())
		.collect();

	#[expect(clippy::type_complexity, reason = "nuh uh")]
	let (map_y, map_x): (Vec<SimpleLinEq<&str, isize>>, Vec<SimpleLinEq<&str, isize>>) =
		strs.iter().map(Location::to_eq).unzip();

	let mut sys_y = SysLinEq::from_iter(map_y);
	let mut sol_y = sys_y.simplify();
	sol_y.extend(sys_y.solve_gauss_reduce().unwrap().into_inner());

	let mut sys_x = SysLinEq::from_iter(map_x);
	let mut sol_x = sys_x.simplify();
	sol_x.extend(sys_x.solve_gauss_reduce().unwrap().into_inner());

	// TODO: extract solutions from system

	Ok(())
}
