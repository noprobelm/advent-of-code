//! Advent of Code 2015 - Day 13: Knights of the Dinner Table
//! https://adventofcode.com/2015/day/13

use itertools::Itertools;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{prelude::*, BufReader};
use std::path::Path;

fn main() {
    let lines = lines_from_file("input.txt");

    let part_1 = part_1(&lines);
    println!("{part_1}");

    let part_2 = part_2(&lines);
    println!("{part_2}");
}

fn part_1(lines: &Vec<String>) -> i32 {
    let mut happiness_permutations: Vec<i32> = Vec::new();
    let mut relationships: HashMap<(&str, &str), i32> = HashMap::new();
    for line in lines {
        let split: Vec<&str> = line.split(" ").collect();
        let person = split[0];
        let neighbor = split.last().unwrap().split(".").nth(0).unwrap();
        let sign: i32 = match split[2] {
            "gain" => 1,
            "lose" => -1,
            _ => panic!["Expected 'gain' or 'lose' in place of word 3 of the puzzle input"],
        };
        let happiness: i32 = sign
            * split[3]
                .parse::<i32>()
                .expect("split[3] is not a valid i32!");
        relationships.entry((person, neighbor)).or_insert(happiness);
    }
    let people: Vec<&str> = relationships
        .keys()
        .map(|x| x.0)
        .collect::<HashSet<&str>>()
        .into_iter()
        .collect();
    let permutations = people.clone().into_iter().permutations(people.len());
    for people in permutations {
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        pairs.push((people[0], people.last().unwrap()));
        for (i, p) in people.iter().enumerate().take(people.len() - 1) {
            pairs.push((p, people[i + 1]));
        }
        let happiness = pairs.iter().fold(0, |acc, (p, n)| {
            acc + relationships.get(&(p, n)).unwrap() + relationships.get(&(n, p)).unwrap()
        });
        happiness_permutations.push(happiness);
    }
    *happiness_permutations.iter().max().unwrap()
}

fn part_2(lines: &Vec<String>) -> i32 {
    let mut happiness_permutations: Vec<i32> = Vec::new();
    let mut relationships: HashMap<(&str, &str), i32> = HashMap::new();
    for line in lines {
        let split: Vec<&str> = line.split(" ").collect();
        let person = split[0];
        let neighbor = split.last().unwrap().split(".").nth(0).unwrap();
        let sign: i32 = match split[2] {
            "gain" => 1,
            "lose" => -1,
            _ => panic!["Expected 'gain' or 'lose' in place of word 3 of the puzzle input"],
        };
        let happiness: i32 = sign
            * split[3]
                .parse::<i32>()
                .expect("split[3] is not a valid i32!");
        relationships.entry((person, neighbor)).or_insert(happiness);
    }
    let mut people: Vec<&str> = relationships
        .keys()
        .map(|x| x.0)
        .collect::<HashSet<&str>>()
        .into_iter()
        .collect();
    for person in &people {
        relationships.insert(("Jeff", person), 0);
        relationships.insert((person, "Jeff"), 0);
    }
    people.push("Jeff");
    let permutations = people.clone().into_iter().permutations(people.len());
    for people in permutations {
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        pairs.push((people[0], people.last().unwrap()));
        for (i, p) in people.iter().enumerate().take(people.len() - 1) {
            pairs.push((p, people[i + 1]));
        }
        let happiness = pairs.iter().fold(0, |acc, (p, n)| {
            acc + relationships.get(&(p, n)).unwrap() + relationships.get(&(n, p)).unwrap()
        });
        happiness_permutations.push(happiness);
    }
    *happiness_permutations.iter().max().unwrap()
}

fn lines_from_file(filename: impl AsRef<Path>) -> Vec<String> {
    let file = File::open(filename).expect("no such file");
    let buf = BufReader::new(file);
    buf.lines()
        .map(|l| l.expect("Could not parse line"))
        .collect()
}
