use crate::adj_map::AdjMap;
use crate::map::Node;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::iter;

use itertools::Itertools;
use thiserror::Error;

/// A map of distances to an origin node.
#[derive(Clone, Debug)]
pub struct NavMap<'a> {
	adj_map: &'a AdjMap,
	origin: Node,
	map: HashMap<Node, usize>,
}

#[derive(Clone, Debug, Error)]
pub enum NavMapErr {
	#[error("light .0 is not present in the adjacency map")]
	NotInAdjMap(usize),
}

impl<'a> NavMap<'a> {
	/// Build from an adjacency map and an origin.
	pub fn build_with_origin(adj_map: &'a AdjMap, origin: Node) -> Result<Self, NavMapErr> {
		Ok(Self {
			adj_map,
			origin,
			map: Self::explore_bfs(adj_map, origin)?,
		})
	}

	/// This map's origin.
	pub fn origin(&self) -> Node {
		self.origin
	}

	/// Distance from origin to this node.
	pub fn distance(&self, dest: Node) -> Option<usize> {
		self.map.get(&dest).copied()
	}

	// TODO: remove?
	// /// Convert into the inner hashmap.
	// pub fn into_hashmap(self) -> HashMap<Node, usize> {
	// 	self.map
	// }

	/// Find the unique best path from our origin to a node.
	///
	/// Returns a `Vec` of nodes containing the start and end nodes. If there
	/// are multiple best paths, returns `None`.
	pub fn unique_best_path(&self, dest: Node) -> Option<Vec<Node>> {
		let mut path = vec![dest];
		while let d = self
			.distance(*path.last().expect("vec is init nonempty and items are not removed"))
			.expect("node was found in map")
			&& d > 0
		{
			let [next] = self.adj_map
				.adjacent(*path.last().expect("vec is init nonempty and items are not removed"))?
				.iter()
				.filter(|next| self.distance(**next).expect("node was found in map") == d - 1)
				.collect_array()?;

			path.push(*next);
		}
		path.reverse();
		Some(path)
	}

	/// Explore using breadth-first search (BFS).
	///
	/// This gives better performance than depth-first on our input data.
	fn explore_bfs(adj_map: &'a AdjMap, origin: Node) -> Result<HashMap<Node, usize>, NavMapErr> {
		let mut explored: HashMap<Node, usize> = iter::once((origin, 0)).collect();
		let mut frontier = VecDeque::<(Node, usize)>::new();
		Self::extend_frontier(&mut frontier, adj_map, origin, 0)?;

		while let Some((node, dist)) = frontier.pop_front() {
			match explored.entry(node) {
				Entry::Vacant(e) => {
					e.insert(dist);
					Self::extend_frontier(&mut frontier, adj_map, node, dist)?;
				},
				Entry::Occupied(mut e) => {
					if *e.get() > dist {
						e.insert(dist);
						Self::extend_frontier(&mut frontier, adj_map, node, dist)?;
					}
				},
			}
		}

		Ok(explored)
	}

	/// Extend our BFS frontier.
	fn extend_frontier(
		frontier: &mut VecDeque<(Node, usize)>,
		map: &AdjMap,
		node: Node,
		current_dist: usize,
	) -> Result<(), NavMapErr> {
		let new = map
			.adjacent(node)
			.ok_or(NavMapErr::NotInAdjMap(node.0))?
			.iter()
			.map(move |next| (*next, current_dist + 1));

		frontier.extend(new);
		Ok(())
	}
}
