use crate::map::Node;

use std::collections::HashSet;
use std::num::ParseIntError;
use std::str::FromStr;

use thiserror::Error;

/// A light; used for parsing.
#[derive(Clone, Debug)]
pub struct Light {
	pub id: Node,
	pub connected: HashSet<Node>,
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
		let (id, connected) = s.split_once('-').ok_or(LightParseErr::NoDelimiter)?;

		let id: usize = id.parse()?;

		let connected = connected
			.split(',')
			.map(|w| w.parse().map(Node))
			.collect::<Result<HashSet<Node>, _>>()?;

		Ok(Self {
			id: Node(id),
			connected,
		})
	}
}

impl From<ParseIntError> for LightParseErr {
	fn from(x: ParseIntError) -> Self {
		Self::InvalidInt(x)
	}
}
