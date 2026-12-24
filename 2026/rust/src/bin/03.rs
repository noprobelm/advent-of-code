//! Advent of Code 2026 - Day 3: Foggy Forest
//! https://adventofcode.com/2026/day/3

use aoc::{IVec2, PuzzleInput};

fn main() {
    aoc::run(&aoc::input!(), part_1, part_2);
}

fn part_1(input: &PuzzleInput) -> u64 {
    let mut num_squares = 0;
    let grid = input.grid();
    for y1 in 0..grid.height() {
        let upper_corners: Vec<usize> = grid
            .row(y1)
            .enumerate()
            .filter_map(|(col, c)| if *c == '#' { Some(col) } else { None })
            .collect();
        for (outer_idx, x1) in upper_corners[..upper_corners.iter().len() - 1]
            .iter()
            .enumerate()
        {
            let mut inner_idx = outer_idx;
            while inner_idx < upper_corners.iter().len() - 1 {
                let x2 = upper_corners[inner_idx + 1];
                let side_length = x2 - x1;
                let y2 = (y1 + side_length) as i32;

                if grid
                    .get(IVec2::new(*x1 as i32, y2))
                    .is_some_and(|val| *val == '#')
                    && grid
                        .get(IVec2::new(x2 as i32, y2))
                        .is_some_and(|val| *val == '#')
                {
                    num_squares += 1;
                }
                inner_idx += 1;
            }
        }
    }
    num_squares
}

fn part_2(_input: &PuzzleInput) -> u64 {
    0
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Square {
    upper_left: IVec2,
    lower_right: IVec2,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_1_1_1: &str = "#...#
.....
.....
.....
#...#";
    const SAMPLE_1_1_2: &str = ".#..#
.....
.....
.#..#
.....";
    const SAMPLE_1_1_3: &str = ".....
.....
.##..
.##..
.....";
    const SAMPLE_1_1_4: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const SAMPLE_1_2_1: &str = "#..#
.##.
.##.
#..#";
    const SAMPLE_1_2_2: &str = "#...#
.....
..#.#
.....
#.#.#";
    const SAMPLE_1_2_3: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const SAMPLE_1_2_4: &str = ".##..
.##.#
.....
#.##.
..##.";
    const SAMPLE_1_5_1: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    const SAMPLE_1_30_1: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn sample_part_1() {
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_1_1)), 1);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_1_2)), 1);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_1_3)), 1);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_1_4)), 1);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_2_1)), 2);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_2_2)), 2);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_2_3)), 2);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_2_4)), 2);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_5_1)), 5);
        assert_eq!(part_1(&PuzzleInput::from(SAMPLE_1_30_1)), 30);
    }

    #[test]
    #[ignore = "fill in the sample"]
    fn sample_part_2() {
        assert_eq!(part_2(&PuzzleInput::from(SAMPLE_1_30_1)), 0);
    }
}
