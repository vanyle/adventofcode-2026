use std::time::Instant;
use std::{collections::HashSet, env::args};

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Debug)]
enum MicroButton {
    Bksp,
    Insert(isize),
    Mul(isize),
    Div(isize),
    Substitute(isize, isize),
    Octal,
}

fn to_octal(mut n: isize) -> isize {
    let mut out: isize = 0;
    let mut place: isize = 1;
    while n > 0 {
        let digit = n & 0b111;
        out += digit * place;
        place *= 10;
        n >>= 3;
    }
    out
}

fn replace_digit(n: isize, search: isize, replace: isize) -> isize {
    let mut mag = n;
    let mut result = 0;
    let mut place = 1;
    while mag > 0 {
        let d = mag % 10;
        let mapped = if d == search { replace } else { d };
        result += mapped * place;
        place *= 10;
        mag /= 10;
    }
    result
}

fn apply(input: isize, button: &MicroButton) -> isize {
    if input == 0 {
        match button {
            MicroButton::Insert(n) => *n,
            MicroButton::Substitute(0, n) => *n,
            _ => 0,
        }
    } else {
        match button {
            // Add n to the right
            MicroButton::Insert(n) => {
                if input >= 1000 {
                    input
                } else {
                    input * 10 + n
                }
            }
            MicroButton::Mul(n) => {
                let r = input * n;
                if r > 9999 { input } else { r }
            }
            MicroButton::Div(n) => input / n,
            MicroButton::Octal => {
                let r = to_octal(input);
                if r > 9999 { input } else { r }
            }
            MicroButton::Bksp => input / 10,
            MicroButton::Substitute(search, replace) => replace_digit(input, *search, *replace),
        }
    }
}

fn run(input: &str) -> isize {
    let available_buttons = input
        .split(' ')
        .map(|button| {
            // parse the buttons
            let content = &button[1..button.len() - 1];
            if content == "bksp" {
                MicroButton::Bksp
            } else if content == "oct" {
                MicroButton::Octal
            } else if &content[0..1] == "*" {
                MicroButton::Mul(content[1..content.len()].parse().unwrap())
            } else if &content[0..1] == "/" {
                MicroButton::Div(content[1..content.len()].parse().unwrap())
            } else if let Some((start, end)) = content.split_once("->") {
                MicroButton::Substitute(start.parse().unwrap(), end.parse().unwrap())
            } else {
                MicroButton::Insert(content.parse().unwrap())
            }
        })
        .collect::<Vec<_>>();

    let mut reachable = HashSet::new(); // <-- Len is ~10k at the end.
    let mut to_explore = vec![0];

    // Optimization ideas:
    // - Threaded DFS somehow?
    // - Trim branches to explore?

    while let Some(position) = to_explore.pop() {
        reachable.insert(position);
        for b in &available_buttons {
            let result = apply(position, b);
            if !reachable.contains(&result) {
                to_explore.push(result);
            }
        }
    }
    reachable.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_work() {
        // replace_digit doesn't like 0 as input.
        assert_eq!(replace_digit(1343, 3, 2), 1242);
        assert_eq!(replace_digit(101, 1, 8), 808);
    }

    #[test]
    fn run_test() {
        assert_eq!(run("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647)
    }
}
