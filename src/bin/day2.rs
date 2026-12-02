use std::io::BufRead;

use itertools::Itertools;

fn main() {
    let program = std::io::stdin()
        .lock()
        .lines()
        .next()
        .unwrap()
        .unwrap()
        .chars()
        .map(|ch| match ch {
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            'r' => 6,
            _ => panic!("bad input"),
        })
        .collect_vec();
    println!("{}", calc(&program));
    println!(
        "{}",
        calc(&program.iter().sorted().copied().rev().collect_vec())
    );
}

fn distance(start: i32, end: i32) -> i32 {
    (end - start + 5) % 6 + 1
}

fn calc(program: &[i32]) -> i32 {
    program
        .iter()
        .fold((0, 0), |(start, d), &i| (i, d + distance(start, i)))
        .1
}
