//! Advent of Code 2015 - Day 4: The Ideal Stocking Stuffer
//! https://adventofcode.com/2015/day/4

use aoc::input;

fn main() {
    let p = input!();
    let secret = p.string();
    let part_1 = part_1(secret);
    println!("Part 1: {part_1}");

    let part_2 = part_2(secret);
    println!("Part 2: {part_2}")
}

fn part_1(secret: &str) -> String {
    let mut n: u32 = 1;
    //    while md5::compute(b"{secret}{n}")[0..5] !=
    let mut data = md5::compute(format!("{}{}", secret, n));
    let mut digest = format!("{:?}", data);
    while &digest[0..5] != "00000" {
        n += 1;
        data = md5::compute(format!("{}{}", secret, n));
        digest = format!("{:?}", data);
    }
    digest
}

fn part_2(secret: &str) -> String {
    let mut n: u32 = 1;
    //    while md5::compute(b"{secret}{n}")[0..5] !=
    let mut data = md5::compute(format!("{}{}", secret, n));
    let mut digest = format!("{:?}", data);
    while &digest[0..6] != "000000" {
        n += 1;
        data = md5::compute(format!("{}{}", secret, n));
        digest = format!("{:?}", data);
    }
    digest
}
