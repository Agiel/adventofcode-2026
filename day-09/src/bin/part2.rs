use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Display},
};

use aocd::*;

#[aocd(2026, 9)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

enum Tile {
    Obstruction,
    Damaged,
    UpDown,
    LeftRight,
    RightDown,
    LeftDown,
    UpRight,
    UpLeft,
}

impl Tile {
    fn score(&self) -> u64 {
        match *self {
            Self::Damaged => 0,
            Self::Obstruction => 0,
            Self::UpDown => 2,
            Self::LeftRight => 3,
            Self::RightDown => 5,
            Self::LeftDown => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }
}

impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::Damaged,
            '|' => Self::UpDown,
            '-' => Self::LeftRight,
            'F' => Self::RightDown,
            '7' => Self::LeftDown,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            _ => panic!(),
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::Obstruction => '#',
            Self::Damaged => '.',
            Self::UpDown => '|',
            Self::LeftRight => '-',
            Self::RightDown => 'F',
            Self::LeftDown => '7',
            Self::UpRight => 'L',
            Self::UpLeft => 'J',
        };
        write!(f, "{c}")
    }
}

#[derive(Default)]
struct Trace {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl TryFrom<&Tile> for Trace {
    type Error = &'static str;

    fn try_from(t: &Tile) -> Result<Self, Self::Error> {
        if matches!(t, &Tile::Damaged) {
            return Err("Damaged");
        }
        Ok(match t {
            Tile::Obstruction => Self::default(),
            Tile::UpDown => Self {
                up: true,
                down: true,
                ..Default::default()
            },
            Tile::LeftRight => Self {
                left: true,
                right: true,
                ..Default::default()
            },
            Tile::RightDown => Self {
                right: true,
                down: true,
                ..Default::default()
            },
            Tile::LeftDown => Self {
                left: true,
                down: true,
                ..Default::default()
            },
            Tile::UpRight => Self {
                up: true,
                right: true,
                ..Default::default()
            },
            Tile::UpLeft => Self {
                up: true,
                left: true,
                ..Default::default()
            },
            Tile::Damaged => unreachable!(),
        })
    }
}

fn find_tile(t: (Option<bool>, Option<bool>, Option<bool>, Option<bool>)) -> Option<Tile> {
    match t {
        (Some(true), Some(true), _, _) => Some(Tile::UpDown),
        (_, _, Some(false), Some(false)) => Some(Tile::UpDown),
        (_, _, Some(true), Some(true)) => Some(Tile::LeftRight),
        (Some(false), Some(false), _, _) => Some(Tile::LeftRight),
        (_, Some(true), _, Some(true)) => Some(Tile::RightDown),
        (Some(false), _, Some(false), _) => Some(Tile::RightDown),
        (_, Some(true), Some(true), _) => Some(Tile::LeftDown),
        (Some(false), _, _, Some(false)) => Some(Tile::LeftDown),
        (Some(true), _, _, Some(true)) => Some(Tile::UpRight),
        (_, Some(false), Some(false), _) => Some(Tile::UpRight),
        (Some(true), _, Some(true), _) => Some(Tile::UpLeft),
        (_, Some(false), _, Some(false)) => Some(Tile::UpLeft),
        _ => None,
    }
}

fn parse(input: &str) -> BTreeMap<(i32, i32), Tile> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.char_indices()
                .map(|(x, c)| ((x as i32, y as i32), Tile::from(c)))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn solve(input: &str) -> u64 {
    let mut tiles = parse(input);

    let mut dirty = tiles
        .iter()
        .filter_map(|(pos, t)| matches!(t, Tile::Damaged).then_some(*pos))
        .collect::<BTreeSet<_>>();

    while !dirty.is_empty() {
        let mut new_dirty = BTreeSet::new();
        for pos in dirty.iter() {
            if new_dirty.contains(pos) {
                new_dirty.remove(pos);
            }
            let up = tiles
                .get(&(pos.0, pos.1 - 1))
                .map(|t| Trace::try_from(t).map(|t| t.down).ok())
                .unwrap_or(Some(false));
            let down = tiles
                .get(&(pos.0, pos.1 + 1))
                .map(|t| Trace::try_from(t).map(|t| t.up).ok())
                .unwrap_or(Some(false));
            let left = tiles
                .get(&(pos.0 - 1, pos.1))
                .map(|t| Trace::try_from(t).map(|t| t.right).ok())
                .unwrap_or(Some(false));
            let right = tiles
                .get(&(pos.0 + 1, pos.1))
                .map(|t| Trace::try_from(t).map(|t| t.left).ok())
                .unwrap_or(Some(false));

            let trace = (up, down, left, right);
            // dbg!(pos, trace);

            if let Some(new_tile) = find_tile(trace) {
                tiles.insert(*pos, new_tile);
                [(0, -1), (0, 1), (-1, 0), (1, 0)].iter().for_each(|d| {
                    let check_pos = (pos.0 + d.0, pos.1 + d.1);
                    if let Some(t) = tiles.get(&check_pos)
                        && matches!(t, Tile::Damaged)
                    {
                        new_dirty.insert(check_pos);
                    }
                });
            }
        }

        // let bottom_right = tiles.keys().last().unwrap();
        // for y in 0..=bottom_right.1 {
        //     for x in 0..=bottom_right.0 {
        //         print!("{}", tiles[&(x, y)]);
        //     }
        //     println!();
        // }
        // println!();

        dirty = new_dirty;
    }

    tiles
        .iter()
        .map(|(pos, t)| t.score() * (1 + 1000 * pos.0 + pos.1) as u64)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), 290521);
    }
}
