use aocd::*;

#[aocd(2026, 11)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

fn solve(input: &str) -> i64 {
    let mut acc = 2026;
    for line in input.lines() {
        let instr = line.split_whitespace().collect::<Vec<_>>();
        if instr.len() > 5 {
            let cmp = instr[8].parse::<i64>().unwrap();
            if !match instr[7] {
                "<" => acc < cmp,
                ">" => acc > cmp,
                _ => panic!(),
            } {
                continue;
            }
        }
        let a = match instr[2] {
            "acc" => acc,
            num => num.parse::<i64>().unwrap(),
        };
        let b = match instr[4] {
            "acc" => acc,
            num => num.parse::<i64>().unwrap(),
        };
        acc = match instr[3] {
            "+" => a + b,
            "-" => a - b,
            _ => panic!(),
        };
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), 3545);
    }
}
