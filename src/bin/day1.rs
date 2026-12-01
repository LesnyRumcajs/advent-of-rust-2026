use std::{collections::HashMap, io::BufRead};

use itertools::Itertools as _;

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .map(|l| l.unwrap().parse::<i32>().unwrap())
        .collect_vec();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn top_3(input: &[i32], rev: bool) -> i32 {
    let mut map = HashMap::new();
    for n in input {
        let entry = map.entry(n).or_insert(0);
        *entry += 1;
    }
    map.iter()
        .sorted_by_key(|x| if rev { *x.1 } else { -x.1 })
        .map(|x| **x.0)
        .take(3)
        .product()
}

fn part1(input: &[i32]) -> i32 {
    top_3(input, false)
}
fn part2(input: &[i32]) -> i32 {
    top_3(input, true)
}
