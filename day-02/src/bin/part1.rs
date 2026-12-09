use aocd::*;

#[aocd(2026, 2)]
fn main() {
    let input = input!();
    let sum = part1(&input);
    dbg!(sum);
}

fn part1(input: &str) -> usize {
    let mut program = input.trim().chars();
    let mut to_find = program.next().unwrap();
    for (steps, color) in "roygbv".chars().cycle().enumerate() {
        if to_find == color {
            match program.next() {
                Some(c) => to_find = c,
                None => return steps,
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(part1(input), 16);
    }
}
