//! Advent of Code 2026 - Day 2: Fulminating Farmland
//! https://adventofcode.com/2026/day/2

use aoc::PuzzleInput;

const NUM_COLORS: u64 = 6;
const REPEATING_COLORS: [Color; 6] = [
    Color::Red,
    Color::Orange,
    Color::Yellow,
    Color::Green,
    Color::Blue,
    Color::Violet,
];
const REPEATING: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    aoc::run(&aoc::input!(), part_1, part_2);
}

fn part_1(input: &PuzzleInput) -> u64 {
    let mut steps = 0;
    let repeated = REPEATING
        .iter()
        .map(|c| {
            Color::try_from(*c)
                .unwrap_or_else(|_| panic!("{}", format!("Invalid color: {c}").to_string()))
        })
        .cycle();
    let mut targets = input.string().chars().map(|c| {
        Color::try_from(c)
            .unwrap_or_else(|_| panic!("{}", format!("Invalid color: {c}").to_string()))
    });
    let mut target = targets.next().expect("Empty puzzle input");
    for (i, c) in repeated.enumerate() {
        if target == c {
            steps += i - steps;
            if let Some(next) = targets.next() {
                target = next
            } else {
                break;
            }
        }
    }
    steps as u64
}

fn part_2(_input: &PuzzleInput) -> u64 {
    0
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Color {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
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

impl Color {
    fn next_color(&self) -> Self {
        match self {
            Self::Red => Self::Orange,
            Self::Orange => Self::Yellow,
            Self::Yellow => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Violet,
            Self::Violet => Self::Red,
        }
    }

    fn num_steps(&self, target: Color) -> u64 {
        let from = *self as u64;
        let to = target as u64;
        if to < from {
            (NUM_COLORS - from) + to
        } else {
            to - from
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "obbvb";

    #[test]
    fn sample_part_1() {
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE)), 16);
    }

    #[test]
    #[ignore = "fill in the sample"]
    fn sample_part_2() {
        assert_eq!(part_2(&PuzzleInput::from(SAMPLE)), 0);
    }
}
