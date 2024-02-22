//! Advent of Code 2015 - Day 19: Medicine for Rudolph
//! https://adventofcode.com/2015/day/19

use aoc::PuzzleInput;
use std::collections::{HashMap, HashSet};
use regex;

fn main() {
    let p = PuzzleInput::new("../data/19.txt");
    let lines = PuzzleInput::lines(&p);
    let mut replacements: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in &lines {
        if line.contains("=>") {
            let split: Vec<&str> = line.split("=>").map(|s| s.trim()).collect();
            replacements.entry(split[0]).and_modify(|v| v.push(split[1])).or_insert(vec![split[1]]);
        }
    }
    let part_1 = part_1(lines.last().unwrap(), &replacements);
    println!("{:?}", part_1.len());
}

fn part_1(medicine: &str, replacements: &HashMap<&str, Vec<&str>>) -> HashSet<String> {
    let mut molecules: HashSet<String> = HashSet::new();
    let re = regex::Regex::new(r"[A-Z][a-z]?").unwrap();
    let matches = re.find_iter(medicine);
    for (_, mat) in matches.enumerate() {
        if let Some(replacement) = replacements.get(mat.as_str()) {
            for mol in replacement {
                let mut new_molecule: String = String::from(&medicine[0..mat.start()]);
                new_molecule.push_str(mol);
                new_molecule.push_str(&medicine[mat.end()..]);
                molecules.insert(new_molecule);
            }
        }
    }
    molecules
}

fn part_2(lines: &Vec<&str>) -> String {
    todo!();
}
