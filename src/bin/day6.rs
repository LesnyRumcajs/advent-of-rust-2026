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
    let (x, y) = part2(&input);
    println!("{x},{y}");
}

type Pos = (i32, i32);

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
        let outer = grid
            .iter()
            .filter(|(_, links)| links.len() < 4)
            .map(|(id, _)| *id)
            .collect::<HashSet<_>>();

        grid.retain(|id, _| !outer.contains(id));
        grid.values_mut()
            .for_each(|links| links.retain(|id| !outer.contains(id)));
    }

    *grid.keys().next().unwrap()
}

fn part2(input: &[(i32, Vec<i32>)]) -> Pos {
    let mut grid: HashMap<i32, HashSet<i32>> = HashMap::new();
    for (id, links) in input.iter().cloned() {
        for link in links {
            grid.entry(id).or_default().insert(link);
            grid.entry(link).or_default().insert(id);
        }
    }

    let mut grid2d: HashMap<i32, Pos> = HashMap::new();

    // row zero
    let (corner, _) = grid.iter().find(|(_id, links)| links.len() == 2).unwrap();
    grid2d.insert(*corner, (0, 0));
    let mut prev_row = vec![*corner];

    loop {
        let candidates = &grid[prev_row.last().unwrap()];
        let next = candidates
            .iter()
            .find(|&id| grid[id].len() < 4 && !grid2d.contains_key(id))
            .unwrap();
        grid2d.insert(*next, (prev_row.len() as i32, 0));
        prev_row.push(*next);

        // corner
        if grid[next].len() == 2 {
            break;
        }
    }

    let mut y = 0;
    while grid2d.len() != grid.len() {
        y += 1;
        prev_row = prev_row
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let id = grid[id]
                    .iter()
                    .filter(|&id| !grid2d.contains_key(id))
                    .exactly_one()
                    .unwrap();
                grid2d.insert(*id, (i as i32, y));
                *id
            })
            .collect_vec();
    }

    let transformations: [fn(Pos) -> Pos; 8] = [
        |(x, y)| (x, y),
        |(x, y)| (-x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, -x),
    ];

    let desired = [(47, 30), (29, 59), (56, 35)];
    for transformation in transformations {
        let id1_pos = transformation(grid2d[&1]);
        let (offset_x, offset_y) = (desired[0].0 - id1_pos.0, desired[0].1 - id1_pos.1);

        let id2_pos = transformation(grid2d[&2]);
        let id3_pos = transformation(grid2d[&3]);

        if id2_pos.0 + offset_x == desired[1].0
            && id2_pos.1 + offset_y == desired[1].1
            && id3_pos.0 + offset_x == desired[2].0
            && id3_pos.1 + offset_y == desired[2].1
        {
            let id2026_pos = transformation(grid2d[&2026]);
            return (id2026_pos.0 + offset_x, id2026_pos.1 + offset_y);
        }
    }

    panic!("no solution!")
}
