use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

use aocd::*;

#[aocd(2026, 10)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

struct Region {
    walkable: BTreeSet<(i32, i32)>,
    robots: Vec<(i32, i32)>,
    shelters: Vec<(i32, i32)>,
}

fn parse(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|r| {
            let mut walkable = BTreeSet::new();
            let mut robots = Vec::new();
            let mut shelters = Vec::new();
            for (y, line) in r.lines().enumerate() {
                for (x, c) in line.char_indices() {
                    let pos = (x as i32, y as i32);
                    match c {
                        '@' => {
                            robots.push(pos);
                            walkable.insert(pos);
                        }
                        'S' => {
                            shelters.push(pos);
                            walkable.insert(pos);
                        }
                        '.' => {
                            walkable.insert(pos);
                        }
                        _ => (),
                    };
                }
            }
            Region {
                walkable,
                robots,
                shelters,
            }
        })
        .collect()
}

fn find_distance(
    start: (i32, i32),
    goal: (i32, i32),
    walkable: &BTreeSet<(i32, i32)>,
) -> Option<i32> {
    let h = |n: (i32, i32)| -> i32 { (n.0 - goal.0).abs() + (n.1 - goal.1).abs() };
    let mut open = BinaryHeap::new();
    open.push((-h(start), start));
    let mut came_from = BTreeMap::new();
    let mut score = BTreeMap::new();
    score.insert(start, 0);

    while !open.is_empty() {
        let current = open.pop().unwrap().1;
        if current == goal {
            return Some(score[&goal]);
        }
        open.retain(|n| n.1 != current);
        for n in [(-1, 0), (1, 0), (0, -1), (0, 1)].iter() {
            let neighbor = (current.0 + n.0, current.1 + n.1);
            if !walkable.contains(&neighbor) {
                continue;
            }
            let tentative = score[&current] + 1;
            if tentative < *score.get(&neighbor).unwrap_or(&i32::MAX) {
                came_from.insert(neighbor, current);
                score.insert(neighbor, tentative);
                open.push((-(tentative + h(neighbor)), neighbor));
            }
        }
    }
    None
}

fn solve(input: &str) -> u64 {
    let regions = parse(input);

    regions
        .iter()
        .map(|r| {
            r.robots
                .iter()
                .zip(r.shelters.iter())
                .map(|(&start, &goal)| find_distance(start, goal, &r.walkable).unwrap() as u64)
                .sum::<u64>()
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), 48384);
    }
}
