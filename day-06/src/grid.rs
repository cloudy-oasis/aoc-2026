use crate::adj_map::AdjMap;
use crate::nav_map::NavMap;

use std::fmt;

use itertools::Itertools;
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Grid<'a> {
	adj_map: &'a AdjMap,
	len: (usize, usize),
	vec: Vec<Node>,
}

#[derive(Debug, Error)]
pub enum GridError {
	#[error("adjacency map is not a rectangle")]
	NotARect,
}

impl<'a> Grid<'a> {
	/// Dims, as `(y, x)`.
	pub fn dims(&self) -> (usize, usize) {
		self.len
	}

	pub fn index(&self, coords: (usize, usize)) -> Option<Node> {
		self.vec.get((coords.0 * self.len.1) + coords.1).copied()
	}

	/// Push another row to this grid.
	///
	/// Returns `Some(())` if a row was pushed, `None` if the grid was already full.
	fn push_next_row(&mut self) -> Option<()> {
		if self.vec.len() >= self.adj_map.len() {
			return None;
		}

		let row = (self.vec.len() - self.len.1)..(self.vec.len());
		let next_row: Vec<Node> = self.vec[row]
			.iter()
			.map(|node| {
				self.adj_map
					.adjacent(*node)
					.expect("node is in grid so should be in map")
					.iter()
					.filter(|adj_n| !self.vec.contains(adj_n))
					.collect_array::<1>()
					.expect("there should be exactly one \"bottom\" connection")
			})
			.map(|[n]| *n)
			.collect();

		self.vec.extend(next_row);

		Some(())
	}
}

impl<'a> TryFrom<&'a AdjMap> for Grid<'a> {
	type Error = GridError;

	fn try_from(map: &'a AdjMap) -> Result<Self, GridError> {
		let corners: [NavMap; 4] = map
			.corners()
			.ok_or(GridError::NotARect)?
			.map(|c| map.nav_from(c).unwrap());

		let first_row = corners
			.iter()
			.array_combinations::<2>()
			.find_map(|[l, r]| l.unique_best_path(r.origin()))
			.expect("some corner pairs should have a unique line between them");

		let row_count = map.len() / first_row.len();
		let mut grid = Self {
			adj_map: map,
			len: (row_count, first_row.len()),
			vec: first_row,
		};

		while let Some(()) = grid.push_next_row() {}
		Ok(grid)
	}
}

impl<'a> fmt::Display for Grid<'a> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		for y in 0..(self.len.0) {
			for x in 0..(self.len.1) {
				write!(f, "|{:4}", self.index((y, x)).expect("manual coords should be in grid").0)?;
			}
			writeln!(f, "|")?;
		}

		Ok(())
	}
}
