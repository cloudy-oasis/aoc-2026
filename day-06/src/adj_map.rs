use crate::light::Light;
use crate::map::Node;
use crate::nav_map::{NavMap, NavMapErr};

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::iter::FromIterator;

use itertools::Itertools;
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct AdjMap(HashMap<Node, HashSet<Node>>);

#[derive(Clone, Debug, Error)]
pub enum BidirectionalizeErr {
	#[error("connected light .0 is not in map")]
	NotInMap(usize),
}

impl AdjMap {
	pub fn corners(&self) -> Option<[Node; 4]> {
		self.0
			.iter()
			.filter(|(_, connected)| connected.len() == 2)
			.map(|(id, _)| *id)
			.collect_array()
	}

	pub fn adjacent(&self, light: Node) -> Option<&HashSet<Node>> {
		self.0.get(&light)
	}

	pub fn nav_from(&self, origin: Node) -> Result<NavMap<'_>, NavMapErr> {
		NavMap::build_with_origin(self, origin)
	}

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
