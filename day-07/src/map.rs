use crate::location::Location::*;
use crate::location::{Location, Name, Pos};

use std::cell::RefCell;
use std::collections::HashMap;

use thiserror::Error;

/// A lazily resolved location map.
#[derive(Clone, Debug)]
pub struct LocationCache(HashMap<Name, RefCell<Location>>);

#[derive(Clone, Debug, Error)]
pub enum ResolutionErr {
	#[error(".0 is not present in the map")]
	NotInMap(Name),
}

impl LocationCache {
	pub fn resolve(&self, name: Name) -> Result<Pos, ResolutionErr> {
		let loc = self
			.0
			.get(&name)
			.ok_or_else(|| ResolutionErr::NotInMap(name.clone()))?
			.borrow()
			.clone();

		let pos = match loc {
			Absolute { pos, .. } => pos,
			Relative { other, diff, .. } => (self.resolve(other)? + diff).expect("OOB"),
			Halfway { others, .. } => (self.resolve(others.0)? + self.resolve(others.1)?) / 2,
		};

		*self.0.get(&name).expect("already obtained").borrow_mut() = Absolute {
			this: name.clone(),
			pos,
		};

		Ok(pos)
	}
}

impl FromIterator<Location> for LocationCache {
	fn from_iter<I>(it: I) -> Self
	where
		I: IntoIterator<Item = Location>,
	{
		Self(
			it.into_iter()
				.map(|loc| (loc.name().to_owned(), RefCell::new(loc)))
				.collect(),
		)
	}
}
