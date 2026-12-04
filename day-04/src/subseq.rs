use crate::color::{Color, PartialColor};

use itertools::{EitherOrBoth, Itertools};

/// Shortest repeating subsequence of a partial slice.
// O(n^2) runtime
pub fn shortest_repeating_subseq(xs: &[PartialColor]) -> Vec<Color> {
	// O(n) iterations
	(1..=(xs.len()))
		// O(n) total inside
		.find_map(|subseq_len| {
			let mut chunks = xs.chunks(subseq_len);
			let initial_subseq: Vec<PartialColor> = chunks.next()
				.expect("chunk_len < xs.len()")
				.to_vec();

			// O(n / chunk_len) \in O(n) iterations worst case
			// O(n) total time on the line
			chunks.try_fold(initial_subseq, fold_subseq_chunk)
				// O(chunk_len) \in O(n) once
				.map(|subseq| subseq.into_iter().map(|c| c.or(Color::Violet)).collect())
		})
		.expect("when subseq_len == xs.len(), a subseq is guaranteed")
}

/// Fold another chunk into the accumulator.
///
/// This requires that `acc.len() >= chunk.len()`, and will panic if this is not the case.
// O(chunk_len)
fn fold_subseq_chunk(
	acc: Vec<PartialColor>,
	chunk: &[PartialColor],
) -> Option<Vec<PartialColor>> {
	acc.into_iter()
		.zip_longest(chunk)
		.map(|i| match i {
			EitherOrBoth::Both(l, r) => match (l, r) {
				(l, PartialColor::None) => Some(l),
				(PartialColor::None, r) => Some(*r),
				(l, r) => (l == *r).then_some(l),
			},
			EitherOrBoth::Left(x) => Some(x),
			EitherOrBoth::Right(_) =>
				unreachable!("subseq.len() == chunk_len >= next_chunk.len()")
		})
	.collect()
}
