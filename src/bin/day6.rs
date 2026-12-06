use std::{
    collections::{HashMap, HashSet},
    io::BufRead,
};

use itertools::Itertools;

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .map(|l| {
            let l = l.unwrap();
            let (a, b) = l.split_once('-').unwrap();
            (
                a.parse::<i32>().unwrap(),
                b.split(',')
                    .map(|n| n.parse::<i32>().unwrap())
                    .collect_vec(),
            )
        })
        .collect_vec();

    println!("{}", part1(&input));
    println!("{}", 0);
}

fn part1(input: &[(i32, Vec<i32>)]) -> i32 {
    let mut grid: HashMap<i32, HashSet<i32>> = HashMap::new();
    for (id, links) in input.iter().cloned() {
        for link in links {
            grid.entry(id).or_default().insert(link);
            grid.entry(link).or_default().insert(id);
        }
    }

    while grid.len() > 1 {
        let mut outer = Vec::new();
        for (id, links) in &grid {
            if links.len() < 4 {
                outer.push(*id);
            }
        }
        for id in outer {
            grid.remove(&id);
            for v in grid.values_mut() {
                v.remove(&id);
            }
        }
    }

    *grid.keys().next().unwrap()
}
