use aocd::*;

#[aocd(2026, 4)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

fn test(barcode: &str, instructions: &str) -> bool {
    for (a, b) in barcode.chars().zip(instructions.chars().cycle()) {
        if a != '?' && a != b {
            return false;
        }
    }
    true
}

fn num_to_colors(num: u32) -> String {
    let mut string = Vec::new();
    let mut num = num;
    loop {
        let remainder = num % 7;
        num /= 7;
        string.push(match remainder {
            1 => 'r',
            2 => 'o',
            3 => 'y',
            4 => 'g',
            5 => 'b',
            6 => 'v',
            0 => 'i', // hack
            _ => panic!(),
        });
        if num == 0 {
            break;
        }
    }
    string.iter().rev().collect()
}

fn solve(input: &str) -> usize {
    let mut instructions_count = 0;
    for barcode in input.lines() {
        let mut n = 1;
        loop {
            let instructions = num_to_colors(n);
            if test(&barcode, &instructions) {
                instructions_count += instructions.len();
                break;
            }
            n += 1;
        }
    }
    instructions_count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), 16);
    }
}
