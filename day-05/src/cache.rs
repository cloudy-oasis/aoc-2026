use crate::button::Button;

use std::cell::RefCell;
use std::collections::HashSet;
use std::iter;
use std::ops::ControlFlow::{self, *};

#[derive(Clone, Debug)]
pub struct DynCache(RefCell<HashSet<usize>>);

impl DynCache {
	pub fn build(buttons: &[Button]) -> Self {
		let cache = Self(RefCell::new(iter::once(0).collect()));
		cache.explore(0, buttons);
		cache
	}

	fn explore(&self, from: usize, buttons: &[Button]) {
		for b in buttons {
			let res = Button::apply_to_bounded(from, *b);
			if self.find_and_insert(res).is_continue() {
				self.explore(res, buttons);
			}
		}
	}

	/// Find and insert a value in the set.
	///
	/// Returns [`Continue`] if we should *continue* exploring deeper,
	/// [`Break`] if not.
	fn find_and_insert(&self, x: usize) -> ControlFlow<()> {
		if !self.0.borrow_mut().contains(&x) {
			self.0.borrow_mut().insert(x);
			Continue(())
		} else {
			Break(())
		}
	}

	pub fn into_set(self) -> HashSet<usize> {
		self.0.into_inner()
	}
}
