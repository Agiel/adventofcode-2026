use aocd::*;

#[aocd(2026, 8)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

struct Parameters<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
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
        .parse()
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
        start,
        length,
    }
}

fn solve(input: &str) -> String {
    let params = parse(input);
    let len = params.start + params.length;
    let mut string = params.seed.to_owned();
    let mut n = 1;
    let mut i = 0;
    while string.len() < len {
        string.push_str(
            &string
                .chars()
                .skip(i)
                .take(n)
                .collect::<String>()
                .chars()
                .rev()
                .collect::<String>(),
        );
        n += 1;
        i += 1;
    }
    string
        .chars()
        .skip(params.start - 1)
        .take(params.length)
        .collect()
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
