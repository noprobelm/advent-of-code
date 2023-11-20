//! Advent of Code 2015 - Day 1
//! https://adventofcode.com/2015/day/1
use core::iter::Map;
use std::fs;

pub fn main() {
    let input = fs::read_to_string("input.txt").expect("Unable to read file");

    let part_1 = part_1(&input);
    println!("(Part 1): Santa ended up on floor #{part_1}");

    let part_2 = part_2(&input);
    println!("(Part 2): Santa first entered the basement at character position {part_2} of the instructions")
}

/// Iterate through each character of the puzzle input, mapping `(` and `)` to `1` or `-1`
/// (respectively). Fold the resulting iterator into a cumulative sum result.
fn part_1(s: &String) -> i32 {
    s.chars()
        .map(|c| match c {
            '(' => 1,
            ')' => -1,
            _ => 0,
        })
        .fold(0, |acc, x| acc + x)
}

/// Map the instructions to i32 as we did in part_1. Do not fold. Iterate through each element of
/// our map and increment `floor` by the value. After we've reached `-1`, return the `i + 1` as the
/// position of the character at which the basement was first entered.
fn part_2(s: &String) -> usize {
    let mut floor: i32 = 0;
    let mut steps = s.chars().map(|c| match c {
        '(' => 1,
        ')' => -1,
        _ => 0,
    });
    for (i, step) in steps.enumerate() {
        floor += step;
        if floor == -1 {
            return (i + 1);
        }
    }
    panic!["Santa never entered the basement. Something must be wrong with the puzzle input."];
}
