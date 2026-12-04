use std::cmp::Ordering::{self, *};
use std::cmp::{Eq, PartialEq, PartialOrd};
use std::ops::Sub;

#[derive(Clone, Copy, Debug)]
pub struct Pos(pub usize, pub usize);

#[derive(Clone, Copy, Debug)]
pub struct Len(pub usize);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Diff(pub isize, pub isize);

#[derive(Clone, Copy, Debug)]
pub struct Square(pub Pos, pub Len);

#[expect(dead_code, reason = "no need to remove them")]
#[derive(Clone, Copy, Debug)]
pub struct RotSquare(pub Pos, pub Diff);

impl Pos {
	pub const fn checked_add(self, d: Diff) -> Option<Self> {
		let y: usize = (self.0 as isize + d.0).try_into().ok()?;
		let x: usize = (self.1 as isize + d.1).try_into().ok()?;

		Some(Self(y, x))
	}
}

impl Diff {
	pub const fn rotate_90(self) -> Self {
		Self(-self.1, self.0)
	}
}

impl Sub<Self> for Pos {
	type Output = Diff;
	fn sub(self, rhs: Pos) -> Diff {
		Diff(
			self.0 as isize - rhs.0 as isize,
			self.1 as isize - rhs.1 as isize,
		)
	}
}

impl PartialOrd for Pos {
	fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
		match (self.0.partial_cmp(&rhs.0)?, self.1.partial_cmp(&rhs.1)?) {
			(Less, Less) => Some(Less),
			(Equal, Equal) => Some(Equal),
			(Greater, Greater) => Some(Greater),
			(_, _) => None,
		}
	}
}

impl PartialEq for Pos {
	fn eq(&self, rhs: &Self) -> bool {
		self.0 == rhs.0 && self.1 == rhs.1
	}
}

impl Eq for Pos {}
