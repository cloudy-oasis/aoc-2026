use std::fmt;
use std::num::ParseIntError;
use std::ops::{Add, Div};
use std::str::FromStr;

use thiserror::Error;

/// A position.
#[derive(Clone, Copy, Debug)]
pub struct Pos(pub usize, pub usize);

/// A difference between positions.
#[derive(Clone, Copy, Debug)]
pub struct Diff(pub isize, pub isize);

/// An item's name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Name(pub String);

/// An item's location.
#[derive(Clone, Debug)]
pub enum Location {
	Absolute { this: Name, pos: Pos },
	Relative { this: Name, other: Name, diff: Diff },
	Halfway { this: Name, others: (Name, Name) },
}

#[derive(Debug, Error)]
pub enum PosParseErr {
	#[error("missing delimiter: invalid format?")]
	MissingDelimiter,

	#[error("invalid number: .0")]
	InvalidNumber(#[from] ParseIntError),
}

#[derive(Debug, Error)]
pub enum NameParseErr {
	#[error("names should not contain whitespace")]
	ContainsWhitespace,

	#[error("names should not contain lowercase")]
	ContainsLowercase,
}

#[derive(Debug, Error)]
pub enum LocationParseErr {
	#[error("missing delimiter: invalid format?")]
	MissingDelimiter,

	#[error("this location didn't match a known format")]
	UnknownFormat,

	#[error("invalid pos: .0")]
	InvalidPos(#[from] PosParseErr),

	#[error("invalid name: .0")]
	InvalidName(#[from] NameParseErr),
}

impl Location {
	pub fn name(&self) -> &Name {
		match self {
			Self::Absolute { this, .. } => this,
			Self::Relative { this, .. } => this,
			Self::Halfway { this, .. } => this,
		}
	}
}

impl Add<Pos> for Pos {
	type Output = Self;
	fn add(self, rhs: Pos) -> Self {
		Self(self.0 + rhs.0, self.1 + rhs.1)
	}
}

impl Add<Diff> for Pos {
	type Output = Option<Self>;
	fn add(self, d: Diff) -> Option<Self> {
		Some(Self(
			(self.0 as isize + d.0).try_into().ok()?,
			(self.1 as isize + d.1).try_into().ok()?,
		))
	}
}

impl Div<usize> for Pos {
	type Output = Self;
	fn div(self, x: usize) -> Self {
		Self(self.0 / x, self.1 / x)
	}
}

impl FromStr for Pos {
	type Err = PosParseErr;

	fn from_str(s: &str) -> Result<Self, PosParseErr> {
		let (a, b) = s.split_once(',').ok_or(PosParseErr::MissingDelimiter)?;
		Ok(Self(a.parse()?, b.parse()?))
	}
}

impl FromStr for Diff {
	type Err = PosParseErr;

	fn from_str(s: &str) -> Result<Self, PosParseErr> {
		let (a, b) = s.split_once(',').ok_or(PosParseErr::MissingDelimiter)?;
		Ok(Self(a.parse()?, b.parse()?))
	}
}

impl FromStr for Name {
	type Err = NameParseErr;

	fn from_str(s: &str) -> Result<Self, NameParseErr> {
		if s.split_whitespace().count() > 1 {
			return Err(NameParseErr::ContainsWhitespace);
		}

		if !s.chars().all(|c| c.is_uppercase()) {
			return Err(NameParseErr::ContainsLowercase);
		}

		Ok(Self(s.to_owned()))
	}
}

impl FromStr for Location {
	type Err = LocationParseErr;

	fn from_str(s: &str) -> Result<Self, LocationParseErr> {
		let (name, tail) = s
			.split_once(" is ")
			.ok_or(LocationParseErr::MissingDelimiter)?;
		let this: Name = name.parse()?;
		if let Some(pos) = tail.strip_prefix("at ") {
			Ok(Self::Absolute {
				this,
				pos: pos.parse()?,
			})
		} else if let Some((diff, name)) = tail.split_once(" from ") {
			Ok(Self::Relative {
				this,
				other: name.parse()?,
				diff: diff.parse()?,
			})
		} else if let Some(pair) = tail.strip_prefix("between ") {
			let (a, b) = pair
				.split_once(" and ")
				.ok_or(LocationParseErr::MissingDelimiter)?;
			Ok(Self::Halfway {
				this,
				others: (a.parse()?, b.parse()?),
			})
		} else {
			Err(LocationParseErr::UnknownFormat)
		}
	}
}

impl fmt::Display for Pos {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "{},{}", self.0, self.1)
	}
}
