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

    let part_2 = part_2(lines.last().unwrap(), &replacements);
    println!("{:?}", part_2);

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

fn part_2(medicine: &str, replacements: &HashMap<&str, Vec<&str>>) -> u32 {
    // I solved this problem using the solution listed here: https://www.reddit.com/r/adventofcode/comments/3xflz8/comment/cy4etju/?utm_source=share&utm_medium=web2x&context=3
    // I will have to revisit this later to truly understand the logic behind this problem. The answer is deterministic: there is no /shortest path/, in fact, there is only one possible path.
    let re = regex::Regex::new(r"[A-Z][a-z]?").unwrap();
    let molecules: Vec<&str> = re.find_iter(medicine).map(|m| m.as_str()).collect();
    let num_molecules = molecules.len();
    let num_separators: usize = molecules.iter().filter(|m| m == &&"Rn" || m == &&"Ar").collect::<Vec<&&str>>().len();
    let num_y: usize = molecules.iter().filter(|m| m == &&"Y").collect::<Vec<&&str>>().len();

    (num_molecules - num_separators - num_y * 2 - 1).try_into().unwrap()
}
