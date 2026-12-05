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
	pub fn apply_to(x: usize, button: Self) -> usize {
		match button {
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
			Ok(Button::Mul(s.parse().map_err(ButtonParseErr::InvalidNumber)?))
		} else if let Some(s) = s.strip_prefix('/') {
			Ok(Button::Div(s.parse().map_err(ButtonParseErr::InvalidNumber)?))
		} else if let Some((l, r)) = s.split_once("->") {
			Ok(Button::Replace {
				source: l.parse().map_err(ButtonParseErr::InvalidNumber)?,
				dest:   r.parse().map_err(ButtonParseErr::InvalidNumber)?,
			})
		// if [A]
		} else {
			Ok(Button::Append(s.parse().map_err(ButtonParseErr::InvalidNumber)?))
		}
	}
}
