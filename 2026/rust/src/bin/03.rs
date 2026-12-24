//! Advent of Code 2026 - Day 3: Foggy Forest
//! https://adventofcode.com/2026/day/3

use aoc::{IVec2, PuzzleInput};

fn main() {
    aoc::run(&aoc::input!(), part_1, part_2);
}

#[allow(clippy::unnecessary_filter_map)]
fn part_1(input: &PuzzleInput) -> u64 {
    let mut num_squares = 0;
    let grid = input.grid();
    for row in 0..grid.height() {
        println!(
            "row idx: {:?}, row: {:?}",
            row,
            grid.row(row).collect::<String>()
        );
        let upper_y: Vec<usize> = grid
            .row(row)
            .enumerate()
            .filter_map(|(col, c)| if *c == '#' { Some(col) } else { None })
            .collect();
        println!("Trees are in positions: {:?}", upper_y);
        let num_trees = upper_y.iter().len();
        if num_trees == 0 {
            println!("");
            continue;
        }
        for (i, left_x) in upper_y[..num_trees - 1].iter().enumerate() {
            let mut k = i;
            while k < num_trees - 1 {
                let right_x = upper_y[k + 1];
                let s = right_x - left_x;
                let lower_y = (row + s) as i32;

                println!(
                    "left x: {:?}, right x: {:?}, upper y: {:?}, lower_y: {:?}, s: {:?}",
                    left_x, right_x, row, lower_y, s
                );
                let lower_left_val = grid.get(IVec2::new(*left_x as i32, lower_y));
                let lower_right_val = grid.get(IVec2::new(right_x as i32, lower_y));
                if lower_left_val.is_some_and(|val| *val == '#')
                    && lower_right_val.is_some_and(|val| *val == '#')
                {
                    let square = Square {
                        upper_left: IVec2::new(row as i32, *left_x as i32),
                        lower_right: IVec2::new(lower_y, right_x as i32),
                    };
                    println!("{:?}", square);
                    num_squares += 1;
                }
                k += 1;
            }
        }
        println!("");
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
