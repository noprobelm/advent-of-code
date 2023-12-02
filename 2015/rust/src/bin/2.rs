//! Advent of Code 2015 - Day 2: I Was Told There Would Be No Math
//! https://adventofcode.com/2015/day/2

use aoc::PuzzleInput;

fn main() {
    let p = PuzzleInput::new("../../../data/2.txt");
    let lines = p.lines();

    let part_1 = part_1(&lines);
    println!("Part 1: {part_1}");

    let part_2 = part_2(&lines);
    println!("Part 2: {part_2}");
}

/// Calculates the total amount of wrapping paper required as a function of the sum of the surface
/// area of all gifts and the smallest side of all gifts.
fn part_1(lines: &Vec<&str>) -> u32 {
    let mut wrapping_paper: u32 = 0;
    for line in lines {
        let dimensions: Vec<u32> = line
            .split("x")
            .map(|d| d.parse::<u32>().expect("Not a valid u32!"))
            .collect();

        let xmas_gift = RectPrism::new(dimensions[0], dimensions[1], dimensions[2]);
        wrapping_paper += xmas_gift.smallest_side();
        wrapping_paper += xmas_gift.surface_area();
    }
    wrapping_paper
}

/// Calculates the total amount of ribbon length required as a function of the sum of the volume of
/// all gifts and the shortest perimeter of all gifts.
fn part_2(lines: &Vec<&str>) -> u32 {
    let mut ribbon: u32 = 0;
    for line in lines {
        let dimensions: Vec<u32> = line
            .split("x")
            .map(|d| d.parse::<u32>().expect("Not a valid u32!"))
            .collect();

        let xmas_gift = RectPrism::new(dimensions[0], dimensions[1], dimensions[2]);
        ribbon += xmas_gift.volume();
        ribbon += xmas_gift.shortest_perimeter();
    }
    ribbon
}

/// Abstraction for a rectangular prism. `a`, `b`, and `c` are the dimensions. This struct relies
/// on `a`, `b`, and `c` being in ascending order. The `new` method will handle this automatically.
struct RectPrism {
    a: u32,
    b: u32,
    c: u32,
}

impl RectPrism {
    fn new(a: u32, b: u32, c: u32) -> Self {
        let mut dimensions = vec![a, b, c];
        dimensions.sort();
        Self { a: a, b: b, c: c }
    }
    fn surface_area(&self) -> u32 {
        2 * self.a * self.b + 2 * self.b * self.c + 2 * self.c * self.a
    }

    fn shortest_perimeter(&self) -> u32 {
        self.a * 2 + self.b * 2
    }

    fn volume(&self) -> u32 {
        self.a * self.b * self.c
    }

    fn smallest_side(&self) -> u32 {
        self.a * self.b
    }
}
