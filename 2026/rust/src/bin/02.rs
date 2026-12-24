//! Advent of Code 2026 - Day 2: Fulminating Farmland
//! https://adventofcode.com/2026/day/2

use aoc::PuzzleInput;

const REPEATING: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    aoc::run(&aoc::input!(), part_1, part_2);
}

fn part_1(input: &PuzzleInput) -> u64 {
    let mut steps: u64 = 0;
    let mut repeated = REPEATING.iter().cycle();
    repeated.next();
    for target in input.string().chars() {
        loop {
            steps += 1;
            // This cannot fail
            if *repeated.next().expect("Empty array") == target {
                break;
            }
        }
    }
    steps
}

fn part_2(input: &PuzzleInput) -> u64 {
    let mut steps: u64 = 0;
    let mut repeated = REPEATING.iter().cycle();
    let mut targets: Vec<Color> = input
        .string()
        .chars()
        .map(|c| {
            Color::try_from(c)
                .unwrap_or_else(|_| panic!("{}", format!("Invalid color: {c}").to_string()))
        })
        .collect();
    targets.sort_unstable();
    repeated.next();
    for target in targets {
        loop {
            steps += 1;
            // This cannot fail
            let next = *repeated.next().expect("Empty array");
            if next == target.into() {
                break;
            }
        }
    }
    steps
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Color {
    Red = 1,
    Violet = 2,
    Blue = 3,
    Green = 4,
    Yellow = 5,
    Orange = 6,
}

impl TryFrom<char> for Color {
    type Error = &'static str;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err("Invalid color input"),
        }
    }
}

impl From<Color> for char {
    fn from(value: Color) -> char {
        match value {
            Color::Red => 'r',
            Color::Violet => 'v',
            Color::Blue => 'b',
            Color::Yellow => 'y',
            Color::Orange => 'o',
            Color::Green => 'g',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_1: &str = "obbvb";
    const SAMPLE_2: &str = "rybryb";

    #[test]
    fn sample_part_1() {
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1)), 16);
    }

    #[test]
    fn sample_part_2() {
        assert_eq!(part_2(&PuzzleInput::from(SAMPLE_2)), 32);
    }
}
