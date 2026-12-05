use std::{collections::HashSet, io::BufRead, str::FromStr};

use itertools::Itertools;

type State = i32;

#[derive(Debug)]
enum Button {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace(i32, i32),
    Oct,
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s
            .chars()
            .filter(|&c| c != '[' && c != ']')
            .collect::<String>();
        let button = if s == "bksp" {
            Button::Bksp
        } else if s == "oct" {
            Button::Oct
        } else if s.contains('>') {
            let (a, b) = s.split_once("->").unwrap();
            Button::Replace(a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap())
        } else if let Some(s) = s.strip_prefix("/") {
            Button::Divide(s.parse::<i32>().unwrap())
        } else if let Some(s) = s.strip_prefix("*") {
            Button::Multiply(s.parse::<i32>().unwrap())
        } else {
            Button::Append(s.parse::<i32>().unwrap())
        };

        Ok(button)
    }
}

impl Button {
    fn press(&self, state: State) -> State {
        match self {
            Button::Append(a) => {
                if state == 0 {
                    *a
                } else {
                    state * 10 + a
                }
            }
            Button::Multiply(a) => {
                if state == 0 {
                    0
                } else {
                    state * a
                }
            }
            Button::Divide(a) => state / a,
            Button::Replace(a, b) => {
                let a = char::from_digit(*a as u32, 10).unwrap();
                let b = char::from_digit(*b as u32, 10).unwrap();

                state
                    .to_string()
                    .chars()
                    .map(|c| match c {
                        c if c == a => b,
                        c => c,
                    })
                    .collect::<String>()
                    .parse::<i32>()
                    .unwrap()
            }
            Button::Oct => format!("{state:o}").parse::<i32>().unwrap(),
            Button::Bksp => state / 10,
        }
    }
}

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .next()
        .map(|l| {
            l.unwrap()
                .split_whitespace()
                .map(|b| b.parse::<Button>().unwrap())
                .collect_vec()
        })
        .unwrap();
    println!("{}", part1(&input));
    println!("{}", part2(&input));
}

fn part1(input: &[Button]) -> i32 {
    let mut set = HashSet::new();
    for presses in 1..=3 {
        for combination in std::iter::repeat_n(input.iter(), presses).multi_cartesian_product() {
            let mut state = 0;
            set.insert(state);
            for button in combination {
                state = button.press(state);
                set.insert(state);
            }
        }
    }
    set.iter().sum::<i32>()
}
fn part2(input: &[Button]) -> i32 {
    let mut set = HashSet::new();
    let mut todo = vec![0];
    while let Some(state) = todo.pop() {
        for button in input {
            let candidate = button.press(state);
            if candidate < 10_000 && set.insert(candidate) {
                todo.push(candidate);
            }
        }
    }
    set.iter().sum::<i32>()
}
