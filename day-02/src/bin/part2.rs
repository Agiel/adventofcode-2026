use std::{arch::naked_asm, collections::BTreeMap};

use aocd::*;

#[aocd(2026, 2)]
fn main() {
    let input = input!();
    let sum = part1(&input);
    dbg!(sum);
}

fn length(start: char, to_find: char) -> usize {
    let mut iter = "roygbv".chars().cycle();
    while iter.next().unwrap() != start {}
    for (steps, color) in iter.enumerate() {
        if to_find == color {
            return steps + 1;
        }
    }
    0
}

fn get_lengths(pattern: &str) -> BTreeMap<(char, char), usize> {
    let mut map = BTreeMap::new();
    for color in pattern.chars() {
        for to_find in pattern.chars() {
            map.insert((color, to_find), length(color, to_find));
        }
    }
    map
}

fn part1(input: &str) -> usize {
    let map = get_lengths("roygbv");
    println!("{:?}", map);
    let mut program = input.trim().chars().collect::<Vec<_>>();
    let mut steps = 0;
    let mut color = 'r';
    loop {
        program.sort_by(|&a, &b| {
            map.get(&(color, a))
                .unwrap()
                .cmp(map.get(&(color, b)).unwrap())
        });
        match program.pop() {
            Some(c) => {
                let s = map.get(&(color, c)).unwrap();
                steps += s;
                color = c;
            }
            None => return steps,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example2.txt");
        assert_eq!(part1(input), 32);
    }
}
