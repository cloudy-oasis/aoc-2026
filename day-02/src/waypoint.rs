use thiserror::Error;

use Waypoint::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Waypoint {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

#[derive(Clone, Debug, Error)]
pub enum WaypointParseErr {
	#[error("invalid char for waypoint")]
	InvalidChar,
}

impl TryFrom<char> for Waypoint {
	type Error = WaypointParseErr;

	fn try_from(x: char) -> Result<Self, WaypointParseErr> {
		match x {
			'r' => Ok(Red),
			'o' => Ok(Orange),
			'y' => Ok(Yellow),
			'g' => Ok(Green),
			'b' => Ok(Blue),
			'v' => Ok(Violet),
			_ => Err(WaypointParseErr::InvalidChar),
		}
	}
}

/// Run a program (calculate its distance).
pub fn run(program: &[Waypoint]) -> usize {
	let mut waypoints = [Red, Orange, Yellow, Green, Blue, Violet]
		.into_iter()
		.cycle()
		.enumerate()
		.skip(1);

	for op in program {
		waypoints
			.find(|(_, i)| i == op)
			.expect("infinite iter that contains all items");
	}

	waypoints.next().expect("infinite iter").0 - 1
}

/// Reorder a program's instructions to maximize its distance.
///
/// There is a neat trick to do this quickly:
///
/// Since the tape is a cycle, the longest instruction is always the same as
/// the previous one. So we need to sort the array, with an unknown predicate.
/// But perhaps the predicate doesn't depend on the current state?
///
/// We know what the first waypoint we want is (because we know the first item
/// on the tape). And since the tape is a cycle, we know what the next optimal
/// item is for a given waypoint; additionally, the `n + 1`-th optimal item is
/// just the optimal next item for the `n`th waypoint.
///
/// And since we know what the first item is, we can deduce a total order for
/// optimality: this is how we want to sort the array.
///
/// Some additional notes:
///
/// - We also don't care about seeing already used colors again (cycling too
///   far), because we're sorting, so we can't see them again.
/// - There is no difference between using and skipping an item.
pub fn maximize_len(program: &mut [Waypoint]) {
	// we use the inverted distance because we're looking for the longest length, so we need to
	// sort in decreasing order.
	fn inv_dist_value(op: &Waypoint) -> usize {
		match op {
			Red => 1,
			Violet => 2,
			Blue => 3,
			Green => 4,
			Yellow => 5,
			Orange => 6,
		}
	}

	program.sort_by_key(inv_dist_value);
}
