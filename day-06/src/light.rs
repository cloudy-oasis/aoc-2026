use std::collections::HashSet;
use std::num::ParseIntError;
use std::str::FromStr;

use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Light {
	pub id: usize,
	pub connected: HashSet<usize>,
}

#[derive(Clone, Debug, Error)]
pub enum LightParseErr {
	#[error("missing light delimiter")]
	NoDelimiter,

	#[error("error while parsing integer")]
	InvalidInt(ParseIntError),
}

impl FromStr for Light {
	type Err = LightParseErr;

	fn from_str(s: &str) -> Result<Self, LightParseErr> {
		let (id, connected) = s
			.split_once('-')
			.ok_or(LightParseErr::NoDelimiter)?;

		let id: usize = id.parse()?;

		let connected = connected
			.split(',')
			.map(|w| w.parse())
			.collect::<Result<HashSet<usize>, _>>()?;

		Ok(Self { id, connected })
	}
}

impl From<ParseIntError> for LightParseErr {
	fn from(x: ParseIntError) -> Self {
		Self::InvalidInt(x)
	}
}
