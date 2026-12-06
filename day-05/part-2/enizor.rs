use std::env::args;
use std::time::Instant;

use aoc::enizor::bitset::{VecBitSet, bitset_size};
use aoc::enizor::parser::Parser;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

enum Button {
    /* [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
    [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
    [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
    [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
    [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
    [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
    */
    Append1Digit(u32),
    AppendNDigit(u32),
    Multiply(u32),
    Divide(u32),
    Replace1Digit(u32, u32),
    ReplaceNDigit(u32, u32),
    Octal,
    Backspace,
}

fn log10(x: u32) -> u32 {
    let mut mul = 1;
    let mut log = 1;
    while mul < x {
        mul *= 10;
        log += 1;
    }
    log
}

impl Button {
    fn parse(input: &mut Parser) -> Option<Self> {
        if input.peek() != Some(&b'[') {
            None
        } else {
            input.cur += 1;
            match input.peek() {
                Some(b'*') => {
                    input.cur += 1;
                    let res = input.parse_usize().map(|x| Self::Multiply(x as u32));
                    assert_eq!(input.peek(), Some(&b']'));
                    input.cur += 1;
                    res
                }
                Some(b'/') => {
                    input.cur += 1;
                    let res = input.parse_usize().map(|x| Self::Divide(x as u32));
                    assert_eq!(input.peek(), Some(&b']'));
                    input.cur += 1;
                    res
                }
                Some(b'o') if &input.bytes[input.cur..input.cur + 4] == "oct]".as_bytes() => {
                    input.cur += 4;
                    Some(Self::Octal)
                }
                Some(b'b') if &input.bytes[input.cur..input.cur + 5] == "bksp]".as_bytes() => {
                    input.cur += 5;
                    Some(Self::Backspace)
                }
                Some(v) if v.is_ascii_digit() => {
                    let x = input.parse_usize().unwrap() as u32;
                    match input.peek() {
                        Some(b']') => {
                            input.cur += 1;
                            if x < 10 {
                                Some(Self::Append1Digit(x))
                            } else {
                                Some(Self::AppendNDigit(x))
                            }
                        }
                        Some(b'-') => {
                            input.cur += 1;
                            assert_eq!(input.peek(), Some(&b'>'));
                            input.cur += 1;
                            let y = input.parse_usize().unwrap() as u32;
                            assert_eq!(input.peek(), Some(&b']'));
                            input.cur += 1;
                            if x < 10 && y < 10 {
                                Some(Self::Replace1Digit(x, y))
                            } else {
                                Some(Self::ReplaceNDigit(x, y))
                            }
                        }
                        _ => panic!(
                            "unexpected Input at pos {} => {:?}!",
                            input.cur,
                            input.peek()
                        ),
                    }
                }
                _ => panic!(
                    "unexpected input at pos {} => {:?}!",
                    input.cur,
                    input.peek()
                ),
            }
        }
    }

    fn apply(&self, mut src: u32) -> u32 {
        match self {
            Self::Append1Digit(x) => src * 10 + x,
            Self::AppendNDigit(x) => src * 10u32.pow(log10(*x)) + x,
            Self::Multiply(x) => src * x,
            Self::Divide(x) => src / x,
            Self::Replace1Digit(x, y) => {
                if src == 0 && *x == 0 {
                    *y
                } else {
                    let mut res = 0;
                    let mut mul = 1;
                    while src > 0 {
                        if src % 10 == *x {
                            res += mul * y;
                        } else {
                            res += mul * (src % 10)
                        }
                        src /= 10;
                        mul *= 10;
                    }
                    res
                }
            }
            Self::ReplaceNDigit(x, y) => {
                let log_x = log10(*x);
                let log_y = log10(*y);
                if src == 0 && *x == 0 {
                    *y
                } else {
                    let mut res = 0;
                    let x_pow10 = 10u32.pow(log_x);
                    let y_pow10 = 10u32.pow(log_y);
                    let mut size = 1;
                    while src > 0 {
                        if src % x_pow10 == *x {
                            res += size * y;
                            src /= x_pow10;
                            size *= y_pow10;
                        } else {
                            res += size * (src % 10);
                            src /= 10;
                            size *= 10;
                        }
                    }
                    res
                }
            }
            Self::Octal => {
                let mut res = 0;
                let mut mul = 1;
                while src > 0 {
                    let octit = src % 8;
                    src /= 8;
                    res += mul * octit;
                    mul *= 10;
                }
                res
            }
            Self::Backspace => src / 10,
        }
    }
}

fn run(input: &str) -> u32 {
    let mut parser = Parser::from_input(&input);
    parser.skip_whitespace();
    let mut buttons = vec![];
    while let Some(btn) = Button::parse(&mut parser) {
        parser.skip_whitespace();
        buttons.push(btn);
    }
    let mut seen = VecBitSet::new(16usize);
    seen.set(0usize);
    let mut res = 0;
    let mut todo = vec![];
    let mut next = vec![0];
    while !next.is_empty() {
        std::mem::swap(&mut todo, &mut next);
        next.clear();
        for val in &todo {
            for btn in &buttons {
                let new_val = btn.apply(*val);
                if new_val < 10000 && new_val > 0 {
                    seen.ensure_size(bitset_size((new_val + 1) as usize));
                    if !seen.test(new_val as usize) {
                        res += new_val;
                        seen.set(new_val as usize);
                        next.push(new_val);
                    }
                }
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647)
    }
}
