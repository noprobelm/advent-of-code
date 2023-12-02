//! Advent of Code 2015 - Day 1: Not Quite Lisp
//! https://adventofcode.com/2015/day/1

extern crate aoc;

pub fn main() {
    let puzzle_input = aoc::PuzzleInput::new("../../../data/1.txt");
    let s = puzzle_input.string();

    let part_1 = part_1(s);
    println!("Part 1: Santa ended up on floor #{part_1}");

    let part_2 = part_2(s);
    println!("Part 2: Santa first entered the basement at character position {part_2} of the instructions")
}

fn part_1(s: &str) -> i32 {
    s.chars()
        .map(|c| match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        })
        .fold(0, |acc, x| acc + x)
}

fn part_2(s: &str) -> usize {
    let mut floor: i32 = 0;
    let steps = s.chars().map(|c| match c {
        '(' => 1,
        ')' => -1,
        _ => 0,
    });
    for (i, step) in steps.enumerate() {
        floor += step;
        if floor == -1 {
            return i + 1;
        }
    }
    println!("Santa never entered the basement. Something must be wrong with the puzzle input.");
    0
}
