use std::{
    cell::RefCell,
    collections::HashSet,
    ops::{Add, Sub},
    rc::Rc,
    str::FromStr,
};

use aoc::PuzzleInput;

const SAMPLE: &str = ".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
struct IVec2 {
    x: i32,
    y: i32,
}

impl IVec2 {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl Sub for IVec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Add for IVec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct Beam {
    position: IVec2,
    neighbors: Vec<Rc<RefCell<Beam>>>,
}

impl Beam {
    fn new(position: IVec2) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Beam {
            position,
            neighbors: Vec::new(),
        }))
    }

    fn count_timelines(&self) -> usize {
        self.count_additional_timelines() + 1
    }

    fn count_additional_timelines(&self) -> usize {
        if self.neighbors.is_empty() {
            0
        } else {
            self.neighbors
                .iter()
                .map(|beam| beam.borrow().count_additional_timelines())
                .sum::<usize>()
                + self.neighbors.len()
                - 1
        }
    }

    fn add_neighbor(from: &Rc<RefCell<Self>>, to: &Rc<RefCell<Self>>) {
        from.borrow_mut().neighbors.push(Rc::clone(to));
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum GridObject {
    Empty,
    Splitter,
    Start,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct ParsePointError;

#[derive(Clone, Debug)]
struct Grid {
    data: Vec<GridObject>,
    start: IVec2,
    width: u32,
    height: u32,
}

impl FromStr for Grid {
    type Err = ParsePointError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split: Vec<&str> = s.split("\n").collect();
        let height = split.iter().len();
        let width = split[0].chars().count();
        let start_idx = split[0]
            .chars()
            .position(|c| c == 'S')
            .ok_or(ParsePointError)?;

        assert!(split.iter().all(|s| s.chars().count() == width));

        let data: Vec<GridObject> = s.chars().filter_map(|val| match val {
            'S' => Some(GridObject::Start),
            '.' => Some(GridObject::Empty),
            '^' => Some(GridObject::Splitter),
            '\n' => None,
            s => panic!(
                "Invalid character found while building Grid. Expected '.', 'S', or '^', found {s}"
            ),
        }).collect();

        Ok(Grid {
            data,
            start: IVec2::new((start_idx % width) as i32, (start_idx / width) as i32),
            width: width as u32,
            height: height as u32,
        })
    }
}

impl Grid {
    fn index(&self, position: IVec2) -> usize {
        assert!(position.x >= 0 && position.x < self.width as i32);
        assert!(position.y >= 0 && position.y < self.height as i32);

        position.y as usize * self.width as usize + position.x as usize
    }

    fn get(&self, position: IVec2) -> GridObject {
        self.data[self.index(position)]
    }
}

fn part_1() -> u32 {
    let p = PuzzleInput::new("../data/7.txt");
    let grid = Grid::from_str(p.string()).expect("Invalid str input for grid");
    let mut y = grid.start.y as u32 + 1;
    let mut splits = 0;
    let mut current_tier = HashSet::from([IVec2::new(grid.start.x, grid.start.y + 1)]);

    while y < grid.height - 1 {
        let mut next_tier = HashSet::new();
        for pos in &current_tier {
            match grid.get(IVec2::new(pos.x, pos.y + 1)) {
                GridObject::Empty => {
                    next_tier.insert(IVec2::new(pos.x, pos.y + 1));
                }
                GridObject::Splitter => {
                    splits += 1;
                    next_tier.insert(IVec2::new(pos.x + 1, pos.y + 1));
                    next_tier.insert(IVec2::new(pos.x - 1, pos.y + 1));
                }
                GridObject::Start => {
                    unreachable!()
                }
            }
        }
        current_tier = next_tier.clone();
        next_tier.clear();

        y += 1;
    }

    splits
}

fn part_2() -> u32 {
    let p = PuzzleInput::new("../data/7.txt");
    let grid = Grid::from_str(p.string()).expect("Invalid str input for grid");

    let mut y = grid.start.y as u32 + 1;
    let root = Beam::new(IVec2::new(grid.start.x, grid.start.y + 1));
    let mut current_tier = vec![root.clone()];

    while y < grid.height - 1 {
        let mut next_tier = vec![];
        for beam in &current_tier {
            let position = beam.borrow().position;
            match grid.get(IVec2::new(position.x, position.y + 1)) {
                GridObject::Empty => {
                    let pos = IVec2::new(position.x, position.y);
                    if let Some(child) = next_tier
                        .iter()
                        .find(|beam: &&Rc<RefCell<Beam>>| beam.borrow().position == pos)
                    {
                        Beam::add_neighbor(beam, child);
                    } else {
                        let child = Beam::new(IVec2::new(pos.x, pos.y + 1));
                        Beam::add_neighbor(beam, &child);
                        next_tier.push(child.clone());
                    }
                }
                GridObject::Splitter => {
                    let pos_left = IVec2::new(position.x + 1, position.y + 1);
                    if let Some(child) = next_tier
                        .iter()
                        .find(|beam: &&Rc<RefCell<Beam>>| beam.borrow().position == pos_left)
                    {
                        Beam::add_neighbor(beam, child);
                    } else {
                        let child = Beam::new(pos_left);
                        Beam::add_neighbor(beam, &child);
                        next_tier.push(child.clone());
                    }

                    let pos_right = IVec2::new(position.x - 1, position.y + 1);
                    if let Some(child) = next_tier
                        .iter()
                        .find(|beam: &&Rc<RefCell<Beam>>| beam.borrow().position == pos_right)
                    {
                        Beam::add_neighbor(beam, child);
                    } else {
                        let child = Beam::new(pos_right);
                        Beam::add_neighbor(beam, &child);
                        next_tier.push(child.clone());
                    }
                }
                GridObject::Start => {
                    unreachable!()
                }
            }
        }
        current_tier = next_tier.clone();
        next_tier.clear();
        y += 1;
    }
    root.borrow().count_timelines() as u32
}

fn main() {
    let part_1 = part_1();
    println!("Part 1: {part_1}");

    let part_2 = part_2();
    println!("Part 2: {part_2}");
}
