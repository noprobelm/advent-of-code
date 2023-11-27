//! Advent of Code 2015 - Day 15: Science for Hungry People
//! https://adventofcode.com/2015/day/15

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;
use std::iter::IntoIterator;

fn main() {
    let ingredients: Vec<Ingredient> = vec![
        Ingredient::Sugar,
        Ingredient::Sprinkles,
        Ingredient::Candy,
        Ingredient::Chocolate,
    ];

    let combinations: Vec<Vec<Ingredient>> = combinations_no_repitition(ingredients, 100);
    let part_1 = part_1(combinations.clone());
    println!(
        "The highest cookie score among all possible {:?} combinations of ingredients is: {part_1}",
        combinations.len()
    );

    let part_2 = part_2(combinations.clone());
    println!("The highest cookie score among all possible {:?} combinations of ingredients which have a calorie score of exactly '500' is: {part_2}", combinations.len());
}

// This algorithm takes any type with the trait IntoIterator, creates a set of its contents, and generates all possible
// combinations without repition. This is achieved using a HashMap<usize, Item>, where the usize key is used to keep
// track of what we've visited so far.
//
// While this function has the advantage of calculating the number of possible combinations of a set of 'n' elements,
// computational speed suffers due to our constant referencing of the HashMap keys. A solution to this could be
// through use of a crate like 'strum', which would allow us to iterate through enum variants.
//
// Adapting the function to accept any type meeting the generic parameters was a fun exercise. Might improve this
// later.
fn combinations_no_repitition<Item, Container>(items: Container, n: usize) -> Vec<Vec<Item>>
where
    Item: Hash + Debug + Copy,
    Container: IntoIterator<Item = Item>,
{
    let h: HashMap<usize, Item> = items.into_iter().enumerate().collect();
    let mut c: Vec<usize> = (0..n).map(|_| 0).collect();
    let mut combinations: Vec<Vec<Item>> =
        Vec::from([c.clone().iter().map(|k| *h.get(&k).unwrap()).collect()]);

    let num_unique = h.len();
    let mut current: usize;
    while c[n - 1] != num_unique - 1 {
        current = 0;
        while c[current] == num_unique - 1 {
            current += 1;
        }
        let reset_val = c[current] + 1;
        for i in 0..=current {
            c[i] = reset_val;
        }
        combinations.push(c.clone().iter().map(|k| *h.get(&k).unwrap()).collect());
    }
    combinations
}

// Calculates the total score for each combination of ingredients (calories exclusive)
fn part_1(combinations: Vec<Vec<Ingredient>>) -> i32 {
    let mut scores: Vec<i32> = Vec::new();
    for v in combinations {
        let (mut capacity, mut durability, mut flavor, mut texture) = (0, 0, 0, 0);
        for i in v {
            capacity += i.attributes().capacity;
            durability += i.attributes().durability;
            flavor += i.attributes().flavor;
            texture += i.attributes().texture;
        }
        if capacity < 0 {
            capacity = 0
        };
        if durability < 0 {
            durability = 0
        };
        if flavor < 0 {
            flavor = 0
        };
        if texture < 0 {
            texture = 0
        };
        scores.push(capacity * durability * flavor * texture);
    }

    *scores.iter().max().unwrap()
}

// Calculates the total score for each combination of ingredients (calories inclusive). Returns the highest scoring
// cookie whose calorie count is also exactly '500'
fn part_2(combinations: Vec<Vec<Ingredient>>) -> i32 {
    let mut scores: Vec<i32> = Vec::new();
    for v in combinations {
        let (mut capacity, mut durability, mut flavor, mut texture, mut calories) = (0, 0, 0, 0, 0);
        for i in v {
            capacity += i.attributes().capacity;
            durability += i.attributes().durability;
            flavor += i.attributes().flavor;
            texture += i.attributes().texture;
            calories += i.attributes().calories;
        }
        if capacity < 0 {
            capacity = 0
        };
        if durability < 0 {
            durability = 0
        };
        if flavor < 0 {
            flavor = 0
        };
        if texture < 0 {
            texture = 0
        };
        if calories < 0 {
            calories = 0
        }
        if calories == 500 {
            scores.push(capacity * durability * flavor * texture)
        };
    }

    *scores.iter().max().unwrap()
}

// Attributes struct for ingredients
#[derive(Copy, Clone, Debug, Hash)]
struct Attributes {
    capacity: i32,
    durability: i32,
    flavor: i32,
    texture: i32,
    calories: i32,
}

impl Attributes {
    fn new(capacity: i32, durability: i32, flavor: i32, texture: i32, calories: i32) -> Self {
        Attributes {
            capacity,
            durability,
            flavor,
            texture,
            calories,
        }
    }
}

// All possible ingredient types
#[derive(Copy, Clone, Debug, Hash)]
enum Ingredient {
    Sugar,
    Sprinkles,
    Candy,
    Chocolate,
}

impl Ingredient {
    fn attributes(&self) -> Attributes {
        match *self {
            Ingredient::Sugar => Attributes::new(0, 0, 0, 0, 0),
            Ingredient::Sprinkles => Attributes::new(0, 0, 0, 0, 0),
            Ingredient::Candy => Attributes::new(0, 0, 0, 0, 0),
            Ingredient::Chocolate => Attributes::new(0, 0, 0, 0, 0),
        }
    }
}
