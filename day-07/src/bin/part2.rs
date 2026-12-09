use std::collections::BTreeMap;

use aocd::*;

#[aocd(2026, 7)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

#[derive(Debug)]
enum Location {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

fn parse(input: &str) -> BTreeMap<String, Location> {
    let mut locations = BTreeMap::new();
    for line in input.lines() {
        let words = line.split_whitespace().collect::<Vec<_>>();
        match words.len() {
            4 => {
                let name = words[0].to_owned();
                let (x, y) = words[3].split_once(',').unwrap();
                locations.insert(name, Location::At(x.parse().unwrap(), y.parse().unwrap()));
            }
            5 => {
                let name = words[0].to_owned();
                let from = words[4].to_owned();
                let (x, y) = words[2].split_once(',').unwrap();
                locations.insert(
                    name,
                    Location::From(x.parse().unwrap(), y.parse().unwrap(), from),
                );
            }
            6 => {
                let name = words[0].to_owned();
                let a = words[3].to_owned();
                let b = words[5].to_owned();
                locations.insert(name, Location::Between(a, b));
            }
            _ => panic!(),
        }
    }
    locations
}

fn eval(name: &str, locations: &BTreeMap<String, Location>) -> (i32, i32) {
    let location = &locations[name];
    match location {
        Location::At(x, y) => (*x, *y),
        Location::From(x, y, from) => {
            let (ox, oy) = eval(from, locations);
            (ox + x, oy + y)
        }
        Location::Between(a, b) => {
            let a = eval(a, locations);
            let b = eval(b, locations);
            ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
        }
    }
}

fn solve(input: &str) -> (i32, i32) {
    let locations = parse(input);
    dbg!(&locations);
    eval("SHOVEL", &locations)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), (10185, 13797));
    }
}
