use crate::adj_map::AdjMap;
use crate::map::Node;
use crate::nav_map::NavMap;

use std::fmt;

use itertools::Itertools;
use thiserror::Error;

/// An actual grid of lights.
///
/// Do not construct this directly; instead, construct [`GridOrientations`].
#[derive(Clone, Debug)]
pub struct Grid<'a> {
	adj_map: &'a AdjMap,
	len: (usize, usize),
	vec: Vec<Node>,
}

/// An iterator through valid grid orientations.
#[derive(Clone, Debug)]
pub struct GridOrientations<'a> {
	adj_map: &'a AdjMap,
	top_rows_left: Vec<Vec<Node>>,
	// this should be an actual lifetime but i'm lazy
	known_pos: &'static [(Node, (usize, usize))],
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

	pub fn find(&self, node: Node) -> Option<(usize, usize)> {
		let raw_index = self
			.vec
			.iter()
			.enumerate()
			.find_map(|(i, n)| if *n == node { Some(i) } else { None })?;
		Some((raw_index / self.len.1, raw_index % self.len.1))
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

impl<'a> GridOrientations<'a> {
	/// Find possible grid orientations from known positions.
	///
	/// Use `&[]` as your positions if you do not want to restrict possible grids.
	pub fn from_known_pos(
		map: &'a AdjMap,
		known_pos: &'static [(Node, (usize, usize))],
	) -> Result<Self, GridError> {
		let corners: [NavMap; 4] = map
			.corners()
			.ok_or(GridError::NotARect)?
			.map(|c| map.nav_from(c).unwrap());

		let top_rows_left = corners
			.iter()
			.array_combinations::<2>()
			.flat_map(|[l, r]| [[l, r], [r, l]])
			.filter_map(|[l, r]| l.unique_best_path(r.origin()))
			.collect();

		Ok(Self {
			adj_map: map,
			top_rows_left,
			known_pos,
		})
	}

	/// Whether a grid matches known positions
	fn matches_pos(
		grid: &Grid,
		known_pos: &'static [(Node, (usize, usize))],
	) -> Option<(isize, isize)> {
		fn diff_for(grid: &Grid, head_n: Node, head_pos: (usize, usize)) -> Option<(isize, isize)> {
			let actual_origin = grid.find(head_n)?;
			Some((
				actual_origin.0 as isize - head_pos.0 as isize,
				actual_origin.1 as isize - head_pos.1 as isize,
			))
		}
		match known_pos {
			[] | [_] => Some((0, 0)),
			[(head_n, head_pos), tail @ ..] => {
				let diff = diff_for(grid, *head_n, *head_pos)?;
				tail.iter()
					.copied()
					.map(|(n, pos)| (n, (pos.0 as isize + diff.0, pos.1 as isize + diff.1)))
					.all(|(n, pos)| {
						(0 <= pos.0 && pos.0 < grid.len.0 as isize)
							&& (0 <= pos.1 && pos.1 < grid.len.1 as isize)
							&& grid
								.index((pos.0 as usize, pos.1 as usize))
								.is_some_and(|x| x == n)
					})
					.then_some(diff)
			},
		}
	}
}

impl<'a> Iterator for GridOrientations<'a> {
	type Item = (Grid<'a>, (isize, isize));

	fn next(&mut self) -> Option<(Grid<'a>, (isize, isize))> {
		while let Some(next_first_row) = self.top_rows_left.pop() {
			let mut grid = Grid {
				adj_map: self.adj_map,
				len: (
					self.adj_map.len() / next_first_row.len(),
					next_first_row.len(),
				),
				vec: next_first_row,
			};
			while let Some(()) = grid.push_next_row() {}
			if let Some(diff) = Self::matches_pos(&grid, self.known_pos) {
				return Some((grid, diff));
			}
		}
		None
	}
}

impl<'a> fmt::Display for Grid<'a> {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		for y in 0..(self.len.0) {
			for x in 0..(self.len.1) {
				write!(
					f,
					"|{:4}",
					self.index((y, x))
						.expect("manual coords should be in grid")
						.0
				)?;
			}
			writeln!(f, "|")?;
		}

		Ok(())
	}
}
