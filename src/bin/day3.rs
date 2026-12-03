use std::io::BufRead;

use itertools::Itertools;

fn main() {
    let input = std::io::stdin()
        .lock()
        .lines()
        .map(|l| l.unwrap().chars().map(|c| c == '#').collect_vec())
        .collect_vec();
    println!("{}", calc(&input, false));
    println!("{}", calc(&input, true));
}

fn calc(input: &[Vec<bool>], rotation: bool) -> i32 {
    let width = input.first().unwrap().len();
    let height = input.len();

    let get_point = |x: i32, y: i32| -> bool {
        if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
            return false;
        }

        input[y as usize][x as usize]
    };

    let mut squares = 0;
    for (x, row) in input.iter().enumerate() {
        for (y, _field) in row.iter().enumerate() {
            for c in 1..=width - y - 1 {
                let x = x as i32;
                let y = y as i32;
                let c = c as i32;
                if rotation {
                    for a in 0..c {
                        if get_point(x, y)
                            && get_point(x - a, y + c - a)
                            && get_point(x + c - a, y + a)
                            && get_point(x + c - a - a, y + c)
                        {
                            squares += 1;
                        }
                    }
                } else {
                    if get_point(x, y)
                        && get_point(x + c, y + c)
                        && get_point(x, y + c)
                        && get_point(x + c, y)
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}
