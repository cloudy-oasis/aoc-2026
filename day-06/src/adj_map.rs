use crate::light::Light;
use crate::map::Node;
use crate::nav_map::{NavMap, NavMapErr};

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::iter::FromIterator;

use itertools::Itertools;
use thiserror::Error;

/// An adjacency map of lights.
#[derive(Clone, Debug)]
pub struct AdjMap(HashMap<Node, HashSet<Node>>);

#[derive(Clone, Debug, Error)]
pub enum BidirectionalizeErr {
	#[error("connected light .0 is not in map")]
	NotInMap(usize),
}

impl AdjMap {
	/// Get the number of nodes in this map.
	pub fn len(&self) -> usize {
		self.0.len()
	}

	/// Get this map's four corners, if it is a rectangle.
	pub fn corners(&self) -> Option<[Node; 4]> {
		self.0
			.iter()
			.filter(|(_, connected)| connected.len() == 2)
			.map(|(id, _)| *id)
			.collect_array()
	}

	/// Get nodes adjacent to a light.
	pub fn adjacent(&self, light: Node) -> Option<&HashSet<Node>> {
		self.0.get(&light)
	}

	/// Build a navmap from a given node.
	pub fn nav_from(&self, origin: Node) -> Result<NavMap<'_>, NavMapErr> {
		NavMap::build_with_origin(self, origin)
	}

	/// Insert implicit nodes into the map.
	///
	/// When parsed, a light's connections are directional, and reverse
	/// connections are not written. Lights with zero connections are omitted
	/// entirely. This adds them to the map, with zero connections.
	fn insert_implicit(map: &mut HashMap<Node, RefCell<HashSet<Node>>>) {
		let implicit: HashSet<Node> = map
			.values()
			.flat_map(|connected| {
				connected
					.borrow()
					.iter()
					.copied()
					.collect::<HashSet<Node>>()
					.into_iter()
			})
			.collect();

		for l in implicit {
			map.entry(l).or_insert_with(|| RefCell::new(HashSet::new()));
		}
	}

	/// Make a map bidirectional.
	///
	/// When parsed, a light's connections are directional, and reverse
	/// connections are not written. This adds these connections to the map.
	fn bidirectionalize(
		map: &HashMap<Node, RefCell<HashSet<Node>>>,
	) -> Result<(), BidirectionalizeErr> {
		for (id, connected) in map {
			for c in connected.borrow().iter() {
				map.get(c)
					.ok_or(BidirectionalizeErr::NotInMap(c.0))?
					.borrow_mut()
					.insert(*id);
			}
		}

		Ok(())
	}
}

impl FromIterator<Light> for AdjMap {
	fn from_iter<I>(iter: I) -> Self
	where
		I: IntoIterator<Item = Light>,
	{
		let mut map: HashMap<Node, RefCell<HashSet<Node>>> = iter
			.into_iter()
			.map(|Light { id, connected }| (id, RefCell::new(connected)))
			.collect();

		Self::insert_implicit(&mut map);
		Self::bidirectionalize(&map).unwrap();

		Self(
			map.into_iter()
				.map(|(id, connected)| (id, connected.into_inner()))
				.collect(),
		)
	}
}
