//! Shared helpers for Advent of Code solutions.
//!
//! ```ignore
//! use aoc::PuzzleInput;
//!
//! fn main() {
//!     aoc::run(&aoc::input!(), part_1, part_2);
//! }
//!
//! fn part_1(input: &PuzzleInput) -> i64 {
//!     input.ints().iter().sum()
//! }
//! ```

mod grid;
mod ivec2;
mod puzzle;
mod runner;

pub use grid::Grid;
pub use ivec2::IVec2;
pub use puzzle::PuzzleInput;
pub use runner::run;
