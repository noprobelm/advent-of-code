//! Advent of Code 2015 - Day 20: Infinite Elves and Infinite Houses
//! https://adventofcode.com/2015/day/20

use aoc::PuzzleInput;

fn main() {
    let p = PuzzleInput::new("../data/20.txt");
    let n: u32 = p.string().parse().expect("Invalid u32");

    let part_1 = part_1(&n);
    println!("{part_1}");

    let part_2 = part_2(&n);
    println!("{part_2}");

}

fn part_1(n: &u32) -> u32 {
    let mut houses: Vec<usize> = vec![0; *n as usize /10 + 1];
    for elf in 1..houses.len() {
        let mut house = elf;
        while house < houses.len() {
            houses[house] += elf * 10;
            house += elf;
        }
    }
    for house in 0..houses.len() {
        if houses[house] >= *n as usize {
            return house as u32;
        }

    }
    panic!("No solution found");
}

fn part_2(n: &u32) -> u32 {
    let mut houses: Vec<usize> = vec![0; *n as usize / 11 + 1];
    for elf in 1..houses.len() {
        let mut house = elf;
        let mut count = 0;
        while house < houses.len() && count < 50 {
            houses[house] += elf * 11;
            house += elf;
            count += 1;
        }
    }
    for house in 0..houses.len() {
        if houses[house] >= *n as usize {
            return house as u32;
        }
    }
    panic!("No solution found")
}
