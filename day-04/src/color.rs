use thiserror::Error;

use Color::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PartialColor {
	Some(Color),
	None,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
	Red,
	Orange,
	Yellow,
	Green,
	Blue,
	Violet,
}

#[derive(Clone, Debug, Error)]
pub enum ColorParseErr {
	#[error("invalid char for waypoint")]
	InvalidChar,
}

impl PartialColor {
	pub const fn or(self, default: Color) -> Color {
		match self {
			Self::Some(c) => c,
			Self::None => default,
		}
	}
}

impl TryFrom<char> for Color {
	type Error = ColorParseErr;
	fn try_from(x: char) -> Result<Self, ColorParseErr> {
		match x {
			'r' => Ok(Red),
			'o' => Ok(Orange),
			'y' => Ok(Yellow),
			'g' => Ok(Green),
			'b' => Ok(Blue),
			'v' => Ok(Violet),
			_ => Err(ColorParseErr::InvalidChar)
		}
	}
}

impl TryFrom<char> for PartialColor {
	type Error = ColorParseErr;
	fn try_from(x: char) -> Result<Self, ColorParseErr> {
		Color::try_from(x)
			.map(Self::Some)
			.or(if x == '?' {
				Ok(Self::None)
			} else {
				Err(ColorParseErr::InvalidChar)
			})
	}
}
