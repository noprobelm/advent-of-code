use std::fmt::Display;
use std::time::Instant;

use crate::PuzzleInput;

/// Runs both parts against the input, printing each answer and how long it took.
pub fn run<A: Display, B: Display>(
    input: &PuzzleInput,
    part_1: impl FnOnce(&PuzzleInput) -> A,
    part_2: impl FnOnce(&PuzzleInput) -> B,
) {
    time_part(1, input, part_1);
    time_part(2, input, part_2);
}

fn time_part<T: Display>(part: u8, input: &PuzzleInput, solve: impl FnOnce(&PuzzleInput) -> T) {
    let start = Instant::now();
    let answer = solve(input);
    let elapsed = start.elapsed();
    println!("Part {part}: {answer} ({elapsed:.2?})");
}
