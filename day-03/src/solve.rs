use crate::geometry::{Len, Pos, Square};

use std::collections::HashSet;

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
					let pos_2 = Pos(pos.0 + len.0, pos.1 + len.0);
					let bottom_y: usize = pos.0 + len.0;
					// OOB check
					(pos_2.0 < y_len) && (pos_2.1 < y_len)
					// candidate check
					&& (forest[bottom_y][pos.1]) && (forest[bottom_y][pos.1 + len.0])
				})
				.collect::<Vec<Square>>()
		})
		.flat_map(|l| l.into_iter())
}
