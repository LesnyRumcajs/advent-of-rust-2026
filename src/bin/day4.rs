use std::io::BufRead;

use itertools::Itertools;

#[derive(PartialEq, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Illegible,
}

impl Color {
    fn from_char(c: char) -> Self {
        use Color::*;
        match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => Illegible,
        }
    }
}

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .map(|l| l.unwrap().chars().map(Color::from_char).collect_vec())
        .collect_vec();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn min_cycle(barcode: &[Color]) -> usize {
    (1..=barcode.len())
        .find(|&k| {
            let mut slots = vec![None; k];
            barcode.iter().enumerate().all(|(i, &c)| {
                if matches!(c, Color::Illegible) {
                    return true;
                }

                match slots[i % k] {
                    None => {
                        slots[i % k] = Some(c);
                        true
                    }
                    Some(x) => x == c,
                }
            })
        })
        .unwrap()
}

fn part1(input: &[Vec<Color>]) -> usize {
    input.iter().map(|barcode| min_cycle(barcode)).sum()
}
fn part2(input: &[Vec<Color>]) -> usize {
    let barcode = input.iter().flatten().copied().collect_vec();
    min_cycle(&barcode)
}
