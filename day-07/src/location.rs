use std::collections::HashMap;
use std::num::ParseIntError;
use std::str::FromStr;

use cpl::geometry;
use cpl::geometry::VParseErr;
use cpl::math::equation::SimpleLinEq;

use thiserror::Error;

pub type Diff = geometry::Diff<2>;
pub type Pos = geometry::Pos<2>;

/// An item's location.
#[derive(Clone, Debug)]
pub enum Location {
	Absolute {
		this: String,
		pos: Pos,
	},
	Relative {
		this: String,
		other: String,
		diff: Diff,
	},
	Halfway {
		this: String,
		others: (String, String),
	},
}

#[derive(Debug, Error)]
pub enum LocationParseErr {
	#[error("missing delimiter: invalid format?")]
	MissingDelimiter,

	#[error("this location didn't match a known format")]
	UnknownFormat,

	#[error("invalid pos: .0")]
	InvalidPos(#[from] VParseErr<ParseIntError>),
}

impl Location {
	pub fn to_eq(&self) -> (SimpleLinEq<&str, isize>, SimpleLinEq<&str, isize>) {
		match self {
			Self::Absolute { this, pos } => (
				SimpleLinEq {
					lhs: HashMap::from([(this.as_str(), 1)]),
					rhs: pos[0].into(),
				},
				SimpleLinEq {
					lhs: HashMap::from([(this.as_str(), 1)]),
					rhs: pos[1].into(),
				},
			),
			Self::Relative { this, other, diff } => (
				SimpleLinEq {
					lhs: HashMap::from([(this.as_str(), 1), (other.as_str(), -1)]),
					rhs: diff[0].into(),
				},
				SimpleLinEq {
					lhs: HashMap::from([(this.as_str(), 1), (other.as_str(), -1)]),
					rhs: diff[1].into(),
				},
			),
			Self::Halfway { this, others } => (
				SimpleLinEq {
					lhs: HashMap::from([
						(this.as_str(), 2),
						(others.0.as_str(), -1),
						(others.1.as_str(), -1),
					]),
					rhs: 0.into(),
				},
				SimpleLinEq {
					lhs: HashMap::from([
						(this.as_str(), 2),
						(others.0.as_str(), -1),
						(others.1.as_str(), -1),
					]),
					rhs: 0.into(),
				},
			),
		}
	}
}

impl FromStr for Location {
	type Err = LocationParseErr;

	fn from_str(s: &str) -> Result<Self, LocationParseErr> {
		let (this, tail) = s
			.split_once(" is ")
			.ok_or(LocationParseErr::MissingDelimiter)?;
		if let Some(pos) = tail.strip_prefix("at ") {
			Ok(Self::Absolute {
				this: this.to_owned(),
				pos: pos.parse()?,
			})
		} else if let Some((diff, name)) = tail.split_once(" from ") {
			Ok(Self::Relative {
				this: this.to_owned(),
				other: name.to_owned(),
				diff: diff.parse()?,
			})
		} else if let Some(pair) = tail.strip_prefix("between ") {
			let (a, b) = pair
				.split_once(" and ")
				.ok_or(LocationParseErr::MissingDelimiter)?;
			Ok(Self::Halfway {
				this: this.to_owned(),
				others: (a.to_owned(), b.to_owned()),
			})
		} else {
			Err(LocationParseErr::UnknownFormat)
		}
	}
}
