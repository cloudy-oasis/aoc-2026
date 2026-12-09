use crate::geometry::{Diff, Len, ORIGIN, Pos, RotSquare, Square};

use std::cmp::Ordering::Greater;
use std::collections::{HashMap, HashSet};

use cpl::{pos, v};
use itertools::Itertools;

/// Find all squares in the input forest.
///
/// Worst case O(n^5/2) or so, best case O(n^2).
pub fn squares(forest: &[&[bool]]) -> impl Iterator<Item = Square> {
	let forest_max = pos![forest.len() as isize, forest[0].len() as isize];
	(0..forest_max[0] as usize)
		// always O(sqrt(n)) iterations
		// x O(n^(3/2)) inside = O(n^(5/2))
		.map(move |y: usize| {
			let mut line_trees: HashSet<isize> = HashSet::new();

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
						.map(move |left_x| {
							Square(pos![y as isize, left_x], Len(x - left_x as usize))
						})
						.collect::<Vec<Square>>();

					line_trees.insert(x as isize);
					candidates.into_iter()
				})
				.filter(|Square(pos, len)| {
					let bottom_y: usize = pos[0] as usize + len.0;
					let pos_2 = pos![bottom_y as isize, pos[1] + len.0 as isize];
					pos_2.is_within(v![0, 0], *forest_max)
					// candidate check
					&& (forest[bottom_y][pos[1] as usize]) && (forest[bottom_y][pos[1] as usize + len.0])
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
			.map(move |(x, _)| pos![y as isize, x as isize])
	})
}

pub fn rotated_squares(forest: &[&[bool]]) -> impl Iterator<Item = RotSquare> {
	let trees: Vec<Pos> = trees(forest).collect();
	let forest_max = pos![
		forest.len() as isize,
		forest.first().map(|l| l.len()).unwrap_or(0) as isize
	];

	let candidates: HashMap<Diff, Vec<Pos>> = trees
		.iter()
		.cartesian_product(trees.iter())
		// y_2 > y_1 && x_2 >= x_1
		.filter(|(a, b)| (b[1] > a[1]) && (b[0] >= a[0]))
		.map(|(a, b)| (*a, *b - *a))
		.fold(HashMap::new(), |mut acc, (pos, diff)| {
			acc.entry(diff).or_insert(Vec::new()).push(pos);
			acc
		});

	candidates.into_iter().flat_map(move |(diff, v)| {
		v.into_iter().filter_map(move |pos_0| {
			// if None, skip (because OOB)
			let pos_2 = pos_0 + diff.rotate_clockwise();
			let pos_3 = pos_2 + diff;
			// don't check pos_0 and pos_1, we know they are true as we
			// checked them during candidate selection
			if (pos_2.loose_cmp(&ORIGIN) == Some(Greater) && pos_2 < forest_max)
				&& (pos_3.loose_cmp(&ORIGIN) == Some(Greater) && pos_3 < forest_max)
				&& forest[pos_2[0] as usize][pos_2[1] as usize]
				&& forest[pos_3[0] as usize][pos_3[1] as usize]
			{
				Some(RotSquare(pos_0, diff))
			} else {
				None
			}
		})
	})
}
