use std::collections::BTreeMap;

use aocd::*;

#[aocd(2026, 1)]
fn main() {
    let input = input!();
    let sum = part1(&input);
    dbg!(sum);
}

fn part1(input: &str) -> u32 {
    let mut ids = BTreeMap::new();
    for id in input.lines() {
        let id = id.parse::<u32>().unwrap();
        ids.entry(id).and_modify(|amount| *amount += 1).or_insert(1);
    }
    let mut ids = ids.iter().collect::<Vec<_>>();
    ids.sort_by_key(|e| -e.1);
    ids.iter().take(3).map(|e| e.0).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(part1(input), 186276);
    }
}
