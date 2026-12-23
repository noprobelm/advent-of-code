use std::fs;
use std::path::Path;

use crate::Grid;

/// The text of a puzzle input, without its trailing newlines.
///
/// All other whitespace is kept, since some puzzles depend on column positions.
#[derive(Debug, Clone)]
pub struct PuzzleInput {
    data: String,
}

/// Loads the input for the current binary, regardless of the working directory.
///
/// The year comes from the calling crate's location and the day from the name of the binary, so
/// `2025/rust/src/bin/07.rs` reads `2025/data/7.txt`. Use `input!(7)` to name the day explicitly.
#[macro_export]
macro_rules! input {
    () => {
        $crate::input!(env!("CARGO_BIN_NAME")
            .parse::<u32>()
            .expect("Binary name is not a day number"))
    };
    ($day:expr) => {
        $crate::PuzzleInput::new(format!(
            "{}/../data/{}.txt",
            env!("CARGO_MANIFEST_DIR"),
            $day
        ))
    };
}

impl PuzzleInput {
    /// Reads a puzzle input from a file. Panics if it can't be read.
    pub fn new(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        let data = fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("Unable to read {}: {e}", path.display()));
        Self::from(data.as_str())
    }

    pub fn string(&self) -> &str {
        &self.data
    }

    pub fn lines(&self) -> Vec<&str> {
        self.data.lines().collect()
    }

    /// Groups of lines separated by a blank line.
    pub fn blocks(&self) -> Vec<&str> {
        self.data.split("\n\n").collect()
    }

    /// Every integer in the input, ignoring all other text.
    ///
    /// A `-` counts as a sign unless it directly follows a digit, so `2-4` is `[2, 4]`.
    pub fn ints(&self) -> Vec<i64> {
        let bytes = self.data.as_bytes();
        let mut ints = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            if !bytes[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let digits = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let negative = digits > 0
                && bytes[digits - 1] == b'-'
                && (digits == 1 || !bytes[digits - 2].is_ascii_digit());
            let start = if negative { digits - 1 } else { digits };
            ints.push(self.data[start..i].parse().expect("Integer out of range"));
        }
        ints
    }

    /// The input as a grid of characters. Panics if the lines differ in length.
    pub fn grid(&self) -> Grid<char> {
        Grid::parse(&self.data, |c| c)
    }
}

/// Builds an input from text, which is handy for testing against a puzzle's sample.
impl From<&str> for PuzzleInput {
    fn from(s: &str) -> Self {
        let data = s.replace("\r\n", "\n");
        PuzzleInput {
            data: data.trim_end_matches('\n').to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_significant_whitespace() {
        let input = PuzzleInput::from("  [A]  \n[B]    \n\n");
        assert_eq!(input.string(), "  [A]  \n[B]    ");
        assert_eq!(input.lines(), ["  [A]  ", "[B]    "]);
    }

    #[test]
    fn normalizes_crlf() {
        let input = PuzzleInput::from("a\r\n\r\nb\r\n");
        assert_eq!(input.blocks(), ["a", "b"]);
    }

    #[test]
    fn extracts_ints() {
        let input = PuzzleInput::from("x=-3, y=14\n2-4 a-5 -");
        assert_eq!(input.ints(), [-3, 14, 2, 4, -5]);
    }
}
