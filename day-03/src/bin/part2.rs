use std::collections::BTreeSet;

use aocd::*;

#[aocd(2026, 3)]
fn main() {
    let input = input!();
    let sum = part1(&input);
    dbg!(sum);
}

fn part1(input: &str) -> usize {
    let mut trees = BTreeSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((x as i32, y as i32));
            }
        }
    }
    let mut squares = 0;
    let tree_vec = trees.iter().collect::<Vec<_>>();
    for (i, (x1, y1)) in tree_vec.iter().enumerate() {
        for (x2, y2) in tree_vec.iter().skip(i + 1) {
            if x1 < x2 && y1 <= y2 {
                let dx = x2 - x1;
                let dy = y2 - y1;
                let x3 = x1 - dy;
                let y3 = y1 + dx;
                let x4 = x2 - dy;
                let y4 = y2 + dx;
                if trees.contains(&(x3, y3)) && trees.contains(&(x4, y4)) {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example2.txt");
        assert_eq!(part1(input), 196);
    }
}
