use std::{collections::HashMap, io::BufRead, str::FromStr, sync::LazyLock};

use itertools::Itertools;
use regex::Regex;

type Point = (i32, i32);
type Offset = (i32, i32);
type Location = String;

#[derive(Debug, Clone)]
enum Instruction {
    Location(Location, Point),
    From(Location, Offset, Location),
    Between(Location, Location, Location),
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        static LOCATION: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^(\w+) is at (\d+),(\d+)$").expect("must be valid"));
        static FROM: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(\w+) is \+?(-?\d+),\+?(-?\d+) from (\w+)$").expect("must be valid")
        });
        static BETWEEN: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(\w+) is between (\w+) and (\w+)$").expect("must be valid")
        });

        let instruction = if let Some(captures) = LOCATION.captures(s) {
            Instruction::Location(
                captures[1].to_owned(),
                (
                    captures[2].parse::<i32>().unwrap(),
                    captures[3].parse::<i32>().unwrap(),
                ),
            )
        } else if let Some(captures) = FROM.captures(s) {
            Instruction::From(
                captures[1].to_owned(),
                (
                    captures[2].parse::<i32>().unwrap(),
                    captures[3].parse::<i32>().unwrap(),
                ),
                captures[4].to_owned(),
            )
        } else if let Some(captures) = BETWEEN.captures(s) {
            Instruction::Between(
                captures[1].to_owned(),
                captures[2].to_owned(),
                captures[3].to_owned(),
            )
        } else {
            panic!("fiasco");
        };
        Ok(instruction)
    }
}

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .map(|l| l.unwrap().parse::<Instruction>().unwrap())
        .collect_vec();
    let result_p1 = part1(&input);
    println!("{},{}", result_p1.0, result_p1.1);
    let result_p2 = part2(&input);
    println!("{},{}", result_p2.0, result_p2.1);
}

fn resolve(map: &HashMap<Location, Instruction>, location: &Location) -> Point {
    //dbg!(location);
    match &map[location] {
        Instruction::Location(_, p) => *p,
        Instruction::From(_, offset, target) => {
            let target_point = resolve(map, target);
            (target_point.0 + offset.0, target_point.1 + offset.1)
        }
        Instruction::Between(_, a, b) => {
            let a = resolve(map, a);
            let b = resolve(map, b);
            ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        }
    }
}

fn part1(input: &[Instruction]) -> Point {
    let mut instructions = HashMap::new();
    for entry in input.iter().cloned() {
        match entry {
            Instruction::Location(ref l, _) => instructions.insert(l.to_owned(), entry),
            Instruction::From(ref l, _, _) => instructions.insert(l.to_owned(), entry),
            Instruction::Between(ref l, _, _) => instructions.insert(l.to_owned(), entry),
        };
    }

    resolve(&instructions, &"SHOVEL".to_owned())
}
fn part2(_input: &[Instruction]) -> Point {
    (-1, -1)
}
