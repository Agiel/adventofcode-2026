use std::collections::BTreeMap;

use aocd::*;

#[aocd(2026, 4)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

fn solve(input: &str) -> usize {
    let input = input.replace("\n", "");
    let mut count = 1;
    'outer: loop {
        let mut map = BTreeMap::new();
        for (i, c) in input.char_indices() {
            if c != '?' {
                let pos = i % count;
                if map.contains_key(&pos) {
                    if map[&pos] != c {
                        count += 1;
                        continue 'outer;
                    }
                } else {
                    map.insert(pos, c);
                }
            }
        }
        return count;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example2.txt");
        assert_eq!(solve(input), 16);
    }
}
