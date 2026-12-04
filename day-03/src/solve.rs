use crate::geometry::{Diff, Len, Pos, RotSquare, Square};

use std::collections::{HashMap, HashSet};

use itertools::Itertools;

/// Find all squares in the input forest.
///
/// Worst case O(n^5/2) or so, best case O(n^2).
pub fn squares(forest: &[&[bool]]) -> impl Iterator<Item = Square> {
	let y_len = forest.len();
	(0..y_len)
		// always O(sqrt(n)) iterations
		// x O(n^(3/2)) inside = O(n^(5/2))
		.map(move |y: usize| {
			let mut line_trees: HashSet<usize> = HashSet::new();

			// rust youtuber: "so i did a little iterating off-screen..."
			forest[y]
				.iter()
				.copied()
				.enumerate()
				.filter(|(_, t)| *t)
				// always O(sqrt(n)) iterations
				// x O(sqrt(n)) inside = O(n^(3/2))
				.flat_map(|(x, _): (usize, _)| {
					// worst case O(sqrt(n)) as there will be that many trees in the set
					let candidates = line_trees
						.iter()
						.copied()
						.map(move |left_x| Square(Pos(y, left_x), Len(x - left_x)))
						.collect::<Vec<Square>>();

					line_trees.insert(x);
					candidates.into_iter()
				})
				.filter(|Square(pos, len)| {
					let bottom_y: usize = pos.0 + len.0;
					let pos_2 = Pos(bottom_y, pos.1 + len.0);
					// OOB check
					(pos_2.0 < y_len) && (pos_2.1 < y_len)
					// candidate check
					&& (forest[bottom_y][pos.1]) && (forest[bottom_y][pos.1 + len.0])
				})
				.collect::<Vec<Square>>()
		})
		.flat_map(|l| l.into_iter())
}

fn trees(forest: &[&[bool]]) -> impl Iterator<Item = Pos> {
	forest.iter().copied().enumerate().flat_map(|(y, line)| {
		line.iter()
			.copied()
			.enumerate()
			.filter(|(_, t)| *t)
			.map(move |(x, _)| Pos(y, x))
	})
}

pub fn rotated_squares(forest: &[&[bool]]) -> impl Iterator<Item = RotSquare> {
	let trees: Vec<Pos> = trees(forest).collect();
	let forest_max = Pos(forest.len(), forest.first().map(|l| l.len()).unwrap_or(0));

	let candidates: HashMap<Diff, Vec<Pos>> = trees
		.iter()
		.cartesian_product(trees.iter())
		// y_2 > y_1 && x_2 >= x_1
		.filter(|(a, b)| (b.1 > a.1) && (b.0 >= a.0))
		.map(|(a, b)| (*a, *b - *a))
		.fold(HashMap::new(), |mut acc, (pos, diff)| {
			acc.entry(diff).or_insert(Vec::new()).push(pos);
			acc
		});

	candidates.into_iter().flat_map(move |(diff, v)| {
		v.into_iter().filter_map(move |pos_0| {
			// if None, skip (because OOB)
			let pos_2 = pos_0.checked_add(diff.rotate_90())?;
			let pos_3 = pos_2.checked_add(diff)?;
			// don't check pos_0 and pos_1, we know they are true as we

			// checked them during candidate selection
			if pos_2 < forest_max
				&& pos_3 < forest_max
				&& forest[pos_2.0][pos_2.1]
				&& forest[pos_3.0][pos_3.1]
			{
				Some(RotSquare(pos_0, diff))
			} else {
				None
			}
		})
	})
}
