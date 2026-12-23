//! Advent of Code 2026 - Day 1: Dusty Shed
//! https://adventofcode.com/2026/day/1

use aoc::PuzzleInput;

fn main() {
    aoc::run(&aoc::input!(), part_1, part_2);
}

fn part_1(input: &PuzzleInput) -> u64 {
    let mut nums: Vec<u64> = input
        .lines()
        .iter()
        .map(|s| s.parse().expect("Unable to parse string into u64"))
        .collect();
    nums.sort_unstable();

    let mut ranges = [(0_u64, 0_usize); 3];
    for run in nums.chunk_by(|a, b| a == b) {
        let (v, n) = (run[0], run.len());
        if n > ranges[0].1 {
            ranges.rotate_right(1);
            ranges[0] = (v, n);
        } else if n > ranges[1].1 {
            ranges[1..].rotate_right(1);
            ranges[1] = (v, n);
        } else if n > ranges[2].1 {
            ranges[2] = (v, n);
        }
    }

    ranges.iter().map(|(v, _)| v).product()
}

fn part_2(input: &PuzzleInput) -> u64 {
    let mut nums: Vec<u64> = input
        .lines()
        .iter()
        .map(|s| s.parse().expect("Unable to parse string into u64"))
        .collect();
    nums.sort_unstable();

    let mut ranges = [(0_u64, 0_usize); 3];
    for (idx, run) in nums.chunk_by(|a, b| a == b).enumerate() {
        let (v, n) = (run[0], run.len());
        if idx < 3 {
            ranges[idx] = (v, n);
        }
        if n < ranges[0].1 {
            ranges.rotate_right(1);
            ranges[0] = (v, n);
        } else if n < ranges[1].1 {
            ranges[1..].rotate_right(1);
            ranges[1] = (v, n);
        } else if n < ranges[2].1 {
            ranges[2] = (v, n);
        }
    }

    ranges.iter().map(|(v, _)| v).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn sample_part_1() {
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE)), 186276);
    }

    #[test]
    fn sample_part_2() {
        assert_eq!(part_2(&PuzzleInput::from(SAMPLE)), 193050);
    }
}
