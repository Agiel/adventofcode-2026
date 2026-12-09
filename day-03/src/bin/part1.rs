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
    let mut width = 0;
    let mut height = 0;
    for (y, line) in input.lines().enumerate() {
        height = height.max(y);
        for (x, c) in line.chars().enumerate() {
            width = width.max(x);
            if c == '#' {
                trees.insert((x, y));
            }
        }
    }
    let mut squares = 0;
    for y1 in 0..height {
        for x1 in 0..width {
            for x2 in x1 + 1..=width {
                if trees.contains(&(x1, y1)) && trees.contains(&(x2, y1)) {
                    let side_length = x2 - x1;
                    let y2 = y1 + side_length;
                    if y2 <= height && trees.contains(&(x1, y2)) && trees.contains(&(x2, y2)) {
                        squares += 1;
                    }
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
        let input = include_str!("./example1.txt");
        assert_eq!(part1(input), 30);
    }
}
