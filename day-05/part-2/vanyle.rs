use std::env::args;
use std::time::Instant;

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

struct Bitset {
    data: Vec<u8>,
}

impl Bitset {
    #[inline]
    fn new(max: isize) -> Bitset {
        let len = ((max as usize) >> 3) + 1;
        Bitset { data: vec![0; len] }
    }

    #[inline]
    fn incl(&mut self, el: isize) {
        let idx = self.index(el);
        let bit = (el as usize) & 7;
        self.data[idx] |= 1u8 << bit;
    }

    #[inline]
    fn contains(&self, el: isize) -> bool {
        let idx = self.index(el);
        let bit = (el as usize) & 7;
        (self.data[idx] & (1u8 << bit)) != 0
    }
    #[inline]
    fn index(&self, el: isize) -> usize {
        (el as usize) >> 3
    }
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
            MicroButton::Insert(n) => input * 10 + n,
            MicroButton::Mul(n) => input * n,
            MicroButton::Div(n) => input / n,
            MicroButton::Octal => to_octal(input),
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

    let mut reachable = Bitset::new(10_000); // <-- Len is ~10k at the end.
    let mut to_explore = vec![0];
    let mut sum = 0;

    while let Some(position) = to_explore.pop() {
        if reachable.contains(position) {
            continue;
        }
        sum += position;
        reachable.incl(position);
        for b in &available_buttons {
            let result = apply(position, b);
            // result is commonly 0, so testing it explicitely helps
            if result > 0 && result <= 9999 && !reachable.contains(result) {
                to_explore.push(result);
            }
        }
    }

    sum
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
