use std::{collections::BTreeSet, panic};

use aocd::*;

#[aocd(2026, 5)]
fn main() {
    let input = input!();
    let sum = solve(&input);
    dbg!(sum);
}

#[derive(Debug, Clone)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, digits: usize) -> usize {
        match self {
            Button::Append(d) => digits * 10 + d,
            Button::Multiply(d) => digits * d,
            Button::Divide(d) => digits / d,
            Button::Replace(a, b) => format!("{digits}")
                .replace(&format!("{a}"), &format!("{b}"))
                .parse()
                .unwrap(),
            Button::Octal => format!("{digits:o}").parse().unwrap(),
            Button::Backspace => digits / 10,
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|btn| match btn {
            "[oct]" => Button::Octal,
            "[bksp]" => Button::Backspace,
            _ => {
                let mut chars = btn.chars().skip(1);
                match chars.next() {
                    Some('*') => Button::Multiply(chars.next().unwrap() as usize - '0' as usize),
                    Some('/') => Button::Divide(chars.next().unwrap() as usize - '0' as usize),
                    Some(a) => {
                        let a = a as usize - '0' as usize;
                        if matches!(chars.next(), Some('-')) {
                            Button::Replace(a, chars.nth(1).unwrap() as usize - '0' as usize)
                        } else {
                            Button::Append(a)
                        }
                    }
                    None => panic!(),
                }
            }
        })
        .collect()
}

fn press(buttons: &Vec<Button>, digits: usize, depth: usize, results: &mut BTreeSet<usize>) {
    for button in buttons.iter() {
        let digits = button.press(digits);
        results.insert(digits);
        if depth < 3 {
            press(buttons, digits, depth + 1, results);
        }
    }
}

fn solve(input: &str) -> usize {
    let buttons = parse(input);
    dbg!(&buttons);
    let mut results = BTreeSet::new();
    press(&buttons, 0, 1, &mut results);
    results.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), 4268);
    }
}
