use crate::adj_map::AdjMap;

use std::collections::{HashMap, VecDeque};
use std::collections::hash_map::Entry;
use std::iter;

use thiserror::Error;

#[derive(Clone, Debug)]
pub struct NavMap<'a> {
	adj_map: &'a AdjMap,
	origin: usize,
	map: HashMap<usize, usize>,
}

#[derive(Clone, Debug, Error)]
pub enum NavMapErr {
	#[error("light .0 is not present in the adjacency map")]
	NotInAdjMap(usize),
}

impl<'a> NavMap<'a> {
	pub fn build_with_origin(
		adj_map: &'a AdjMap,
		origin: usize,
	) -> Result<Self, NavMapErr> {
		Ok(Self {
			adj_map,
			origin,
			map: Self::explore_bfs(adj_map, origin)?,
		})
	}

	fn explore_bfs(
		adj_map: &'a AdjMap,
		origin: usize,
	) -> Result<HashMap<usize, usize>, NavMapErr> {
		let mut explored: HashMap<usize, usize> = iter::once((origin, 0)).collect();
		let mut frontier = VecDeque::<(usize, usize)>::new();
		Self::extend_frontier(&mut frontier, adj_map, origin, 0)?;

		while let Some((node, dist)) = frontier.pop_front() {
			match explored.entry(node) {
				Entry::Vacant(e) => {
					e.insert(node);
					Self::extend_frontier(&mut frontier, adj_map, node, dist)?;
				}
				Entry::Occupied(mut e) => {
					if *e.get() > dist {
						e.insert(dist);
						Self::extend_frontier(&mut frontier, adj_map, node, dist)?;
					}
				}
			}
		}

		Ok(explored)
	}

	fn extend_frontier(
		frontier: &mut VecDeque<(usize, usize)>,
		map: &AdjMap,
		node: usize,
		current_dist: usize,
	) -> Result<(), NavMapErr> {
		let new = map
			.adjacent(node)
			.ok_or(NavMapErr::NotInAdjMap(node))?
			.iter()
			.map(move |next| (*next, current_dist + 1));

		frontier.extend(new);
		Ok(())
	}
}
