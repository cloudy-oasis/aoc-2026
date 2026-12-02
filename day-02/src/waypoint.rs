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
			_ => Err(WaypointParseErr::InvalidChar)
		}
	}
}

#[derive(Clone, Debug, Error)]
pub enum WaypointParseErr {
	#[error("invalid char for waypoint")]
	InvalidChar,
}
