use std::num::ParseIntError;
use std::str::FromStr;

use thiserror::Error;

#[derive(Clone, Copy, Debug)]
pub enum Button {
	Append(usize),
	Mul(usize),
	Div(usize),
	Replace { source: usize, dest: usize },
	Octal,
	Backspace,
}

#[derive(Clone, Debug, Error)]
pub enum ButtonParseErr {
	#[error("button is missing brackets")]
	NoBrackets,

	#[error("couldn't parse number: .0")]
	InvalidNumber(ParseIntError),
}

impl Button {
	pub fn apply_to_unbounded(x: usize, button: Self) -> usize {
		match button {
			Self::Append(b) => Self::append(x, b),
			Self::Mul(b) => x * b,
			Self::Div(b) => x / b,
			Self::Replace { source, dest } => Self::replace(x, source, dest),
			Self::Octal => Self::octal(x),
			Self::Backspace => x / 10,
		}
	}

	pub fn apply_to_bounded(x: usize, button: Self) -> usize {
		match Self::apply_to_unbounded(x, button) {
			result @ ..=9999 => result,
			_ => x,

		}
	}

	fn append(x: usize, button: usize) -> usize {
		assert!(button <= 9, "invalid digit for appending");
		(x * 10) + button
	}

	fn replace(x: usize, source: usize, dest: usize) -> usize {
		let source = Self::to_char(source).expect("invalid digit for replacement");
		let dest = Self::to_char(dest).expect("invalid digit for replacement");
		format!("{x}")
			.chars()
			.map(|c| if c == source { dest } else { c })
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

impl FromStr for Button {
	type Err = ButtonParseErr;

	fn from_str(s: &str) -> Result<Self, ButtonParseErr> {
		let s = s
			.strip_circumfix('[', ']')
			.ok_or(ButtonParseErr::NoBrackets)?;

		if s == "oct" {
			Ok(Button::Octal)
		} else if s == "bksp" {
			Ok(Button::Backspace)
		} else if let Some(s) = s.strip_prefix('*') {
			Ok(Button::Mul(
				s.parse().map_err(ButtonParseErr::InvalidNumber)?,
			))
		} else if let Some(s) = s.strip_prefix('/') {
			Ok(Button::Div(
				s.parse().map_err(ButtonParseErr::InvalidNumber)?,
			))
		} else if let Some((l, r)) = s.split_once("->") {
			Ok(Button::Replace {
				source: l.parse().map_err(ButtonParseErr::InvalidNumber)?,
				dest: r.parse().map_err(ButtonParseErr::InvalidNumber)?,
			})
		// if [A]
		} else {
			Ok(Button::Append(
				s.parse().map_err(ButtonParseErr::InvalidNumber)?,
			))
		}
	}
}

#[cfg(test)]
#[rustfmt::skip]
mod test {
	use super::Button;

	#[test]
	fn button_append() {
		let cases = [
			( 0, Button::Append(0),   0),
			( 0, Button::Append(2),   2),
			( 2, Button::Append(0),  20),
			( 2, Button::Append(2),  22),
			(10, Button::Append(0), 100),
			(10, Button::Append(2), 102),
		];

		for (n, b, result) in cases {
			assert_eq!(Button::apply_to_unbounded(n, b), result);
		}
	}

	#[test]
	fn button_mul() {
		let cases = [
			( 0, Button::Mul( 0),   0),
			( 0, Button::Mul( 2),   0),
			( 2, Button::Mul( 0),   0),
			( 2, Button::Mul( 2),   4),
			(10, Button::Mul(10), 100),
		];

		for (n, b, result) in cases {
			assert_eq!(Button::apply_to_unbounded(n, b), result);
		}
	}

	#[test]
	fn button_div() {
		let cases = [
			( 1, Button::Div(1),  1),
			( 0, Button::Div(2),  0),
			( 4, Button::Div(2),  2),
			( 5, Button::Div(2),  2),
			(10, Button::Div(10), 1),
		];

		for (n, b, result) in cases {
			assert_eq!(Button::apply_to_unbounded(n, b), result);
		}
	}

	#[test]
	fn button_replace() {
		let cases = [
			(121, Button::Replace { source: 1, dest: 3 }, 323),
			(0, Button::Replace { source: 0, dest: 2 }, 2),
		];

		for (n, b, result) in cases {
			assert_eq!(Button::apply_to_unbounded(n, b), result);
		}
	}

	#[test]
	fn button_octal() {
		let cases = [
			(123, Button::Octal, 173),
			(173, Button::Octal, 255),
		];

		for (n, b, result) in cases {
			assert_eq!(Button::apply_to_unbounded(n, b), result);
		}
	}

	#[test]
	fn button_backspace() {
		let cases = [
			(0, Button::Backspace, 0),
			(10, Button::Backspace, 1),
			(12, Button::Backspace, 1),
			(1, Button::Backspace, 0),
		];

		for (n, b, result) in cases {
			assert_eq!(Button::apply_to_unbounded(n, b), result);
		}
	}
}
