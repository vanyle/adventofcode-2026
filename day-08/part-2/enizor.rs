use std::env::args;
use std::time::Instant;

use aoc::enizor::parser::Parser;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn undo_step(seed_len: usize, mut pos: usize) -> usize {
    // after n steps starting with seed of size l,
    // we get a total length of l + n(n+1)/2
    // => the step n is enohg to reach pos P as long as
    // n(n+1) > 2(P-l)
    // or n> (-1 + sqrt(1+8(P-l)))/2
    // 2n+1 > sqrt(1+8(P-l)) >= floor(sqrt(1+8(P-l)))
    while pos >= seed_len {
        let mut n = (1 + 8 * (pos - seed_len)).isqrt() / 2;
        if n * n + n <= 2 * (pos - seed_len) {
            n += 1;
        }
        let last_len = seed_len + (n - 1) * n / 2;
        debug_assert!(last_len <= pos);
        pos = 2 * n - 2 - (pos - last_len);
    }
    pos
}

fn run(input: &str) -> String {
    let mut parser = Parser::from_input(&input);
    parser.cur += 6;
    let seed_len = parser.parse_alphabetic().unwrap().len();
    let seed = &input[6..6 + seed_len];
    parser.skip_whitespace();
    parser.cur += 16;
    let start = parser.parse_usize().unwrap() + 100000000000000;
    parser.skip_whitespace();
    parser.cur += 17;
    let len = parser.parse_usize().unwrap();
    let mut res = String::with_capacity(len);
    for k in start..start + len {
        res.push(seed.as_bytes()[undo_step(seed.len(), k - 1)] as char);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("Seed: abcde
Password start: 60
Password length: 8
"),
            "edebcaac"
        )
    }
}
