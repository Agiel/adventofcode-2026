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

fn press(
    buttons: &Vec<Button>,
    digits: usize,
    results: &mut BTreeSet<usize>,
    visited: &mut BTreeSet<usize>,
) {
    for button in buttons.iter() {
        let new_digits = button.press(digits);
        let digits = if new_digits <= 9999 {
            new_digits
        } else {
            digits
        };
        results.insert(digits);
        if !visited.contains(&digits) {
            visited.insert(digits);
            press(buttons, digits, results, visited);
        }
    }
}

fn solve(input: &str) -> usize {
    let buttons = parse(input);
    dbg!(&buttons);
    let mut results = BTreeSet::new();
    let mut visited = BTreeSet::new();
    press(&buttons, 0, &mut results, &mut visited);
    results.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let input = include_str!("./example1.txt");
        assert_eq!(solve(input), 35332647);
    }
}
