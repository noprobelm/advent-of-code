//! Advent of Code 2015 - Day 18: Like a GIF For Your Yard
//! https://adventofcode.com/2015/day/18

use std::ops::Add;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use aoc::PuzzleInput;

fn main() {
    let p = PuzzleInput::new("../data/18.txt");
    let lines = PuzzleInput::lines(&p);

    let part_1_num_on = part_1(&lines);
    println!("{part_1_num_on}");

    let part_2_num_on = part_2(&lines);
    println!("{part_2_num_on}");
}

fn part_1(lines: &Vec<&str>) -> String {
    let mut lights: Vec<Vec<Light>> = Vec::new();
    for (y, row) in lines.iter().enumerate() {
        let mut light_row: Vec<Light> = Vec::new();
        for (x, c) in row.chars().enumerate() {
            let state = match c {
                '#' => State::On,
                _ => State::Off,
            };
            light_row.push(Light::new(Coordinate::new(x as i32, y as i32), state));
        }
        lights.push(light_row);
    }
    let mut automaton = Automaton::new(lights);
    automaton.evolve(100);
    automaton.summarize()
}

fn part_2(lines: &Vec<&str>) -> String {
    let mut lights: Vec<Vec<Light>> = Vec::new();
    for (y, row) in lines.iter().enumerate() {
        let mut light_row: Vec<Light> = Vec::new();
        for (x, c) in row.chars().enumerate() {
            let state = match c {
                '#' => State::On,
                _ => State::Off,
            };
            if (x, y) == (0, 0) || (x, y) == (0, 99) || (x, y) == (99, 0) || (x, y) == (99, 99) {
                light_row.push(Light::new(Coordinate::new(x as i32, y as i32), State::On));
            }
            else {
                light_row.push(Light::new(Coordinate::new(x as i32, y as i32), state));
            }
        }
        lights.push(light_row);
    }
    let mut automaton = Automaton::new(lights);
    automaton.evolve_2(100);
    automaton.summarize()
}


#[derive(Debug, Clone)]
struct Automaton {
    generation: usize,
    lights: Vec<Vec<Light>>,
    xmax: i32,
    ymax: i32
}

#[derive(Debug, Copy, Clone)]
struct Coordinate {
    x: i32,
    y: i32,
}

impl Coordinate {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl Add for Coordinate {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
enum State {
    On,
    Off,
}

#[derive(Debug, Clone)]
struct Light {
    coord: Coordinate,
    state: State,
}

impl Light {
    fn new(coord: Coordinate, state: State) -> Self {
        Self { coord, state }
    }
}

#[derive(Debug, EnumIter)]
enum Moore {
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl Automaton {
    fn new(lights: Vec<Vec<Light>>) -> Self {
        let generation: usize = 0;
        let xmax = (lights.len() - 1) as i32;
        let ymax = (lights.len() - 1) as i32;
        Self { generation, lights, xmax, ymax }
    }

    fn evolve(&mut self, generations: usize) {
        for _ in 0..generations {
            let mut new_lights: Vec<Vec<Light>> = Vec::new();
            for (y, row) in self.lights.iter().enumerate() {
                let mut new_row: Vec<Light> = Vec::new();
                for (x, light) in row.iter().enumerate() {
                    let neighbors = self.get_neighbors(light.coord);
                    let num_on = neighbors.iter().fold(0, |acc, light| if light.state == State::On {acc + 1} else {acc});
                    match light.state {
                        State::On => {
                            if num_on == 2 || num_on == 3 {
                                new_row.push(light.clone())
                            }
                            else {
                                new_row.push(Light::new(light.coord, State::Off))
                            }
                        },
                        State::Off => {
                            if num_on == 3 {
                                new_row.push(Light::new(light.coord, State::On))
                            }
                            else {
                                new_row.push(light.clone())
                            }
                        }
                    }
                }
                new_lights.push(new_row);
            }
            self.lights = new_lights;
            self.generation += 1;
        }

    }

    fn evolve_2(&mut self, generations: usize) {
        for _ in 0..generations {
            let mut new_lights: Vec<Vec<Light>> = Vec::new();
            for (y, row) in self.lights.iter().enumerate() {
                let mut new_row: Vec<Light> = Vec::new();
                for (x, light) in row.iter().enumerate() {
                    if (x, y) == (0, 0) || (x, y) == (0, 99) || (x, y) == (99, 0) || (x, y) == (99, 99) {
                        new_row.push(light.clone());
                        continue;
                    }
                    let neighbors = self.get_neighbors(light.coord);
                    let num_on = neighbors.iter().fold(0, |acc, light| if light.state == State::On {acc + 1} else {acc});
                    match light.state {
                        State::On => {
                            if num_on == 2 || num_on == 3 {
                                new_row.push(light.clone())
                            }
                            else {
                                new_row.push(Light::new(light.coord, State::Off))
                            }
                        },
                        State::Off => {
                            if num_on == 3 {
                                new_row.push(Light::new(light.coord, State::On))
                            }
                            else {
                                new_row.push(light.clone())
                            }
                        }
                    }
                }
                new_lights.push(new_row)
            }
            self.lights = new_lights;
            self.generation += 1;
        }

    }

    fn get_neighbors(&self, coord: Coordinate) -> Vec<&Light> {
        let mut neighbors: Vec<&Light> = Vec::new();
        for neighbor in Moore::iter() {
            let neighbor_coord = match neighbor {
                Moore::North => coord + Coordinate::new(0, 1),
                Moore::NorthEast => coord + Coordinate::new(1, 1),
                Moore::East => coord + Coordinate::new(1, 0),
                Moore::SouthEast => coord + Coordinate::new(1, -1),
                Moore::South => coord + Coordinate::new(0, -1),
                Moore::SouthWest => coord + Coordinate::new(-1, -1),
                Moore::West => coord + Coordinate::new(-1, 0),
                Moore::NorthWest => coord + Coordinate::new(-1, 1),
            };
            if neighbor_coord.x >= 0 && neighbor_coord.y >= 0 && neighbor_coord.x <= self.xmax && neighbor_coord.y <= self.ymax {
                neighbors.push(&self.lights[neighbor_coord.y as usize][neighbor_coord.x as usize]);
            }
        }
        neighbors
    }

    fn summarize(&self) -> String {
        let mut num_on = 0;
        let mut num_off = 0;
        for row in &self.lights {
            for light in row {
                match light.state {
                    State::On => num_on += 1,
                    State::Off => {num_off += 1}
                }
            }
        }
        format!("On: {}, Off: {}", num_on, num_off)
        }

}

