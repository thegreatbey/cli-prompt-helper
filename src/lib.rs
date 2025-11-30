#![forbid(unsafe_code)]
//! Minimal helpers for prompting on the command line.
//! These functions print to stdout, flush, then read a line from stdin.
//! They block until the user presses Enter.

use std::io::{self, BufRead, BufReader, Write};
use std::str::FromStr;

/// Error type for prompt operations. Wraps I/O errors and one-shot parse failures into a small, user-friendly enum.
#[derive(Debug)]
pub enum PromptError {
	Io(std::io::Error),
	Parse(String),
}

impl From<std::io::Error> for PromptError {
	fn from(err: std::io::Error) -> Self {
		PromptError::Io(err)
	}
}

impl std::fmt::Display for PromptError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			PromptError::Io(e) => write!(f, "I/O error: {e}"),
			PromptError::Parse(msg) => write!(f, "parse error: {msg}"),
		}
	}
}

impl std::error::Error for PromptError {
	fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
		match self {
			PromptError::Io(e) => Some(e),
			PromptError::Parse(_) => None,
		}
	}
}

/// Ask once and return the entered line with the trailing newline removed.
/// - prints the given prompt, flushes stdout, then reads a line from stdin
/// - removes only the final `\n`/`\r\n`, keeping other whitespace intact
/// This function blocks on stdin.
/// #Examples
/// ```no_run
/// use cli_prompt_helper::prompt_str;
///
/// let name = prompt_str("name: ").unwrap();
/// println!("hi, {name}");
/// ```
pub fn prompt_str(prompt: &str) -> Result<String, PromptError> {
	//print prompt and flush so it shows immediately
	let mut out = io::stdout();
	out.write_all(prompt.as_bytes())?;
	out.flush()?;

	//read line and strip only the trailing newline(s)
	let stdin = io::stdin();
	let mut reader = BufReader::new(stdin.lock());
	internal::read_line(&mut reader)
}

/// Ask once showing a default, returning the default if the user presses Enter. The prompt is shown as: `{prompt} [{default}]: `.
/// If the user enters nothing (just Enter), `default` is returned.
/// Otherwise, the entered text is returned with only the trailing newline removed.
///
/// This function blocks on stdin.
/// #Examples
/// ```no_run
/// use cli_prompt_helper::prompt_default;
/// let city = prompt_default("city", "London").unwrap();
/// println!("city: {city}");
/// ```
pub fn prompt_default(prompt: &str, default: &str) -> Result<String, PromptError> {
	//show prompt like: city [London]: 
	let formatted = format!("{prompt} [{default}]: ");
	let mut out = io::stdout();
	out.write_all(formatted.as_bytes())?;
	out.flush()?;

	//if empty input, return default, else return input without trailing newline(s)
	let stdin = io::stdin();
	let mut reader = BufReader::new(stdin.lock());
	match internal::read_line(&mut reader)? {
		s if s.is_empty() => Ok(default.to_string()),
		s => Ok(s),
	}
}

/// Ask once and parse the answer into `T` using `FromStr`.
/// On parse failure, returns `PromptError::Parse` with a human-friendly message.
/// This function trims surrounding whitespace before parsing to be lenient.
///
/// This function blocks on stdin.
/// # Examples
/// ```no_run
/// use cli_prompt_helper::prompt_parse;
///
/// let age: u32 = prompt_parse("age: ").unwrap();
/// println!("age+1: {}", age + 1);
/// ```
pub fn prompt_parse<T>(prompt: &str) -> Result<T, PromptError>
where
	T: FromStr,
	T::Err: ToString,
{
	//print prompt and flush
	let mut out = io::stdout();
	out.write_all(prompt.as_bytes())?;
	out.flush()?;

	//read line, then parse with FromStr
	let stdin = io::stdin();
	let mut reader = BufReader::new(stdin.lock());
	let raw = internal::read_line(&mut reader)?;
	let trimmed = raw.trim();
	match trimmed.parse::<T>() {
		Ok(v) => Ok(v),
		Err(e) => Err(PromptError::Parse(e.to_string())),
	}
}

/// Ask a yes/no question, accepting `y/yes` or `n/no` (case-insensitive).
/// - empty answer returns the provided `default`
/// - prints the prompt with a `[Y/n]` or `[y/N]` hint based on `default`
/// This function blocks on stdin.
/// # Examples
/// ```no_run
/// use cli_prompt_helper::prompt_yes_no;
///
/// let proceed = prompt_yes_no("continue?", true).unwrap();
/// println!("proceed: {proceed}");
/// ```
pub fn prompt_yes_no(prompt: &str, default: bool) -> Result<bool, PromptError> {
	//add [Y/n] or [y/N] hint to make expected answers clear
	let hint = if default { "[Y/n]" } else { "[y/N]" };
	let formatted = format!("{prompt} {hint} ");
	let mut out = io::stdout();
	out.write_all(formatted.as_bytes())?;
	out.flush()?;

	//read, treat empty as default, else match accepted forms
	let stdin = io::stdin();
	let mut reader = BufReader::new(stdin.lock());
	let ans = internal::read_line(&mut reader)?;
	let ans = ans.trim().to_ascii_lowercase();
	if ans.is_empty() {
		return Ok(default);
	}
	match ans.as_str() {
		"y" | "yes" => Ok(true),
		"n" | "no" => Ok(false),
		_ => Err(PromptError::Parse("expected yes or no".to_string())),
	}
}

mod internal {
	use super::*;

	//read a single line from any BufRead, stripping only trailing newline(s)
	pub(crate) fn read_line<R: BufRead>(reader: &mut R) -> Result<String, PromptError> {
		//collect into a String using read_line
		let mut buf = String::new();
		reader.read_line(&mut buf)?;
		//remove trailing \r and \n without touching other whitespace
		if buf.ends_with('\n') {
			buf.pop();
			//windows may have \r\n
			if buf.ends_with('\r') {
				buf.pop();
			}
		}
		Ok(buf)
	}

	//generic helpers used in tests to simulate stdin/stdout
	#[cfg(test)]
	pub(crate) fn prompt_default_from<R: BufRead, W: Write>(
		mut writer: W,
		prompt: &str,
		default: &str,
		reader: &mut R,
	) -> Result<String, PromptError> {
		writer.write_all(format!("{prompt} [{default}]: ").as_bytes())?;
		writer.flush()?;
		let s = read_line(reader)?;
		if s.is_empty() {
			Ok(default.to_string())
		} else {
			Ok(s)
		}
	}

	#[cfg(test)]
	pub(crate) fn prompt_parse_from<T, R: BufRead, W: Write>(
		mut writer: W,
		prompt: &str,
		reader: &mut R,
	) -> Result<T, PromptError>
	where
		T: FromStr,
		T::Err: ToString,
	{
		writer.write_all(prompt.as_bytes())?;
		writer.flush()?;
		let raw = read_line(reader)?;
		let trimmed = raw.trim();
		trimmed
			.parse::<T>()
			.map_err(|e| PromptError::Parse(e.to_string()))
	}

	#[cfg(test)]
	pub(crate) fn prompt_yes_no_from<R: BufRead, W: Write>(
		mut writer: W,
		prompt: &str,
		default: bool,
		reader: &mut R,
	) -> Result<bool, PromptError> {
		let hint = if default { "[Y/n]" } else { "[y/N]" };
		writer.write_all(format!("{prompt} {hint} ").as_bytes())?;
		writer.flush()?;
		let ans = read_line(reader)?;
		let ans = ans.trim().to_ascii_lowercase();
		if ans.is_empty() {
			return Ok(default);
		}
		match ans.as_str() {
			"y" | "yes" => Ok(true),
			"n" | "no" => Ok(false),
			_ => Err(PromptError::Parse("expected yes or no".to_string())),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::internal::*;
	use super::*;
	use std::io::Cursor;

	#[test]
	fn trims_only_newline() {
		//keep spaces, remove only newline and optional \r
		let data = b"  hello  \r\n";
		let mut cur = Cursor::new(&data[..]);
		let got = read_line(&mut cur).unwrap();
		assert_eq!(got, "  hello  ");
	}

	#[test]
	fn default_used_on_empty() {
		let mut input = Cursor::new(b"\n");
		let mut sink = Vec::new();
		let got = prompt_default_from(&mut sink, "color", "blue", &mut input).unwrap();
		assert_eq!(got, "blue");
	}

	#[test]
	fn default_overridden_when_nonempty() {
		let mut input = Cursor::new(b"red\n");
		let mut sink = Vec::new();
		let got = prompt_default_from(&mut sink, "color", "blue", &mut input).unwrap();
		assert_eq!(got, "red");
	}

	#[test]
	fn parse_ok_u32() {
		let mut input = Cursor::new(b"42\n");
		let mut sink = Vec::new();
		let n: u32 = prompt_parse_from(&mut sink, "age: ", &mut input).unwrap();
		assert_eq!(n, 42);
	}

	#[test]
	fn parse_fail_reports_error() {
		let mut input = Cursor::new(b"notanint\n");
		let mut sink = Vec::new();
		let err = prompt_parse_from::<u32, _, _>(&mut sink, "age: ", &mut input).unwrap_err();
		match err {
			PromptError::Parse(msg) => assert!(!msg.is_empty()),
			_ => panic!("expected parse error"),
		}
	}

	#[test]
	fn yes_no_accepts_variants_and_default() {
		//empty -> default true
		let mut input1 = Cursor::new(b"\n");
		let mut sink1 = Vec::new();
		assert_eq!(
			prompt_yes_no_from(&mut sink1, "continue?", true, &mut input1).unwrap(),
			true
		);
		//n -> false
		let mut input2 = Cursor::new(b"n\n");
		let mut sink2 = Vec::new();
		assert_eq!(
			prompt_yes_no_from(&mut sink2, "continue?", true, &mut input2).unwrap(),
			false
		);
		//YES -> true
		let mut input3 = Cursor::new(b"YES\n");
		let mut sink3 = Vec::new();
		assert_eq!(
			prompt_yes_no_from(&mut sink3, "continue?", false, &mut input3).unwrap(),
			true
		);
	}
}


