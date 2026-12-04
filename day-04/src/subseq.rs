use crate::color::{Color, PartialColor};

use itertools::{EitherOrBoth, Itertools};

pub fn shortest_repeating_subseq(xs: &[PartialColor]) -> Vec<Color> {
	for subseq_len in 1..=(xs.len()) {
		let mut chunks = xs.chunks(subseq_len);
		let subseq: Vec<PartialColor> = chunks.next()
			.expect("chunk_len < xs.len()")
			.to_vec();
		let subseq: Result<Vec<PartialColor>, ()> = chunks
			.try_fold(subseq, |subseq_acc, next_chunk| {
				subseq_acc.into_iter()
					.zip_longest(next_chunk)
					.map(|i| match i {
						EitherOrBoth::Both(l, r) => match (l, r) {
							(l @ _, PartialColor::None) => Ok(l),
							(PartialColor::None, r @ _) => Ok(*r),
							(l, r) => if l == *r {
								Ok(l)
							} else {
								Err(())
							},
						},
						EitherOrBoth::Left(x) => Ok(x),
						EitherOrBoth::Right(_) =>
							unreachable!("subseq.len() == chunk_len >= next_chunk.len()")
					})
				.collect()
			});
		match subseq {
			Ok(subseq) => return subseq.into_iter().map(|c| c.or(Color::Violet)).collect(),
			Err(()) => continue,
		}
	}

	unreachable!("when subseq_len == xs.len(), a subseq is guaranteed")
}
