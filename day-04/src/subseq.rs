use crate::color::{Color, PartialColor};

use itertools::Itertools;

pub fn shortest_repeating_subseq(xs: &[PartialColor]) -> Vec<Color> {
	for subseq_len in 1..=(xs.len()) {
		let mut chunks = xs.chunks(subseq_len);
		let subseq: Vec<PartialColor> = chunks.next()
			.expect("chunk_len < xs.len()")
			.to_vec();
		let subseq = chunks
			.try_fold(subseq, |mut subseq_acc, next_chunk| {
				panic!()
			});
		match subseq {
			Some(subseq) => return subseq.into_iter().map(|c| c.or(Color::Violet)).collect(),
			None => continue,
		}
	}

	unreachable!("when subseq_len == xs.len(), a subseq is guaranteed")
}
