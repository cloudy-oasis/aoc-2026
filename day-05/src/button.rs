use std::iter;
use std::num::NonZeroUsize;

#[derive(Clone, Copy, Debug)]
pub enum Button {
	Append(usize),
	Mul(usize),
	Div(usize),
	Replace {
		source: usize,
		dest: usize,
	},
	Octal,
	Backspace,
}

impl Button {
	pub fn apply_to(self, x: usize) -> usize {
		match self {
			Self::Append(b) => Self::append(x, b),
			Self::Mul(b) => x * b,
			Self::Div(b) => x / b,
			Self::Replace { source, dest } => Self::replace(x, source, dest),
			Self::Octal => Self::octal(x),
			Self::Backspace => x / 10,
		}
	}

	fn append(x: usize, button: usize) -> usize {
		assert!(button <= 9, "invalid digit for appending");
		(x * 10) + button
	}

	fn replace(x: usize, source: usize, dest: usize) -> usize {
		let source = Self::to_char(source).expect("invalid digit for replacement");
		let dest = Self::to_char(dest).expect("invalid digit for replacement");
		format!("{x}").chars().map(|c| {
			if c == source {
				dest
			} else {
				c
			}
		})
		.collect::<String>()
		.parse::<usize>()
		.expect("formatted using format! and digits replaced were checked")
	}

	fn octal(x: usize) -> usize {
		format!("{x:o}").parse().expect("created by format")
	}

	fn to_char(x: usize) -> Option<char> {
		match x {
			0 => Some('0'),
			1 => Some('1'),
			2 => Some('2'),
			3 => Some('3'),
			4 => Some('4'),
			5 => Some('5'),
			6 => Some('6'),
			7 => Some('7'),
			8 => Some('8'),
			9 => Some('9'),
			_ => None,
		}
	}
}
