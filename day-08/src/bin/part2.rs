use aocd::*;

#[aocd(2026, 8)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

struct Parameters<'a> {
    seed: &'a str,
    start: u64,
    length: u64,
}

fn parse(input: &'_ str) -> Parameters<'_> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_once(": ").unwrap().1;
    let start = lines
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse::<u64>()
        .unwrap();
    let length = lines
        .next()
        .unwrap()
        .split_once(": ")
        .unwrap()
        .1
        .parse()
        .unwrap();
    Parameters {
        seed,
        start: start + 100_000_000_000_000,
        length,
    }
}

// sum = seed_len + n (n + 1) / 2
// n = (-1 + sqrt(1 + 8 * (sum - seed_len))) / 2
fn char_at(i: u64, seed: &str) -> char {
    if i <= seed.len() as u64 {
        return seed.chars().nth(i as usize - 1).unwrap();
    }
    let n = (f64::sqrt((8 * (i - seed.len() as u64) + 1) as f64) - 1f64) / 2f64;
    let n = n.ceil() as u64;
    let sum = n * (n + 1) / 2 + seed.len() as u64;
    let i_0 = n + (sum - i);
    char_at(i_0, seed)
}

fn solve(input: &str) -> String {
    let params = parse(input);
    let mut password = String::new();
    for n in params.start..params.start + params.length {
        password.push(char_at(n as u64, params.seed));
    }
    password
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), "dceacbed");
    }
}
