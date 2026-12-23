//! Advent of Code 2026 - Day 1: Dusty Shed
//! https://adventofcode.com/2026/day/1

use aoc::PuzzleInput;

fn main() {
    aoc::run(&aoc::input!(), part_1, part_2);
}

fn part_1(_input: &PuzzleInput) -> u64 {
    0
}

fn part_2(_input: &PuzzleInput) -> u64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "";

    #[test]
    #[ignore = "fill in the sample"]
    fn sample_part_1() {
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE)), 0);
    }

    #[test]
    #[ignore = "fill in the sample"]
    fn sample_part_2() {
        assert_eq!(part_2(&PuzzleInput::from(SAMPLE)), 0);
    }
}
