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

type Location = u64;

fn key_to_id(key: &str) -> Location {
    assert!(key.len() <= 12);
    let mut res = 0;
    res += key.len() as u64;
    res <<= 4;
    for (i, b) in key.as_bytes().iter().enumerate() {
        res += (b - b'A') as u64;
        if i < key.len() - 1 {
            res <<= 5;
        }
    }
    res
}

#[allow(unused)]
fn id_to_key(mut key: Location) -> String {
    let len = key & 0xF;
    key >>= 4;
    let mut res = String::new();
    for _b in 0..len {
        let c = ((key & 0x1F) as u8 + b'A') as char;
        res.push(c);
        key >>= 5;
    }
    res
}

#[derive(Clone, Copy, Debug)]
enum Rule {
    Between(Location, Location, Location),
    Vector(Location, i32, i32, Location),
    At(Location, i32, i32),
}

impl Rule {
    fn parse(parser: &mut Parser) -> Self {
        let key1 = key_to_id(&parser.parse_alphabetic().unwrap());
        assert_eq!(&parser.bytes[parser.cur..parser.cur + 4], " is ".as_bytes());
        parser.cur += 4;
        match parser.peek().unwrap() {
            b'a' => {
                assert_eq!(&parser.bytes[parser.cur..parser.cur + 3], "at ".as_bytes());
                parser.cur += 3;
                let x = parser.parse_isize().unwrap() as i32;
                parser.cur += 1;
                let y = parser.parse_isize().unwrap() as i32;
                Self::At(key1, x, y)
            }
            b'b' => {
                assert_eq!(
                    &parser.bytes[parser.cur..parser.cur + 8],
                    "between ".as_bytes()
                );
                parser.cur += 8;
                let key2 = key_to_id(&parser.parse_alphabetic().unwrap());
                assert_eq!(
                    &parser.bytes[parser.cur..parser.cur + 5],
                    " and ".as_bytes()
                );
                parser.cur += 5;
                let key3 = key_to_id(&parser.parse_alphabetic().unwrap());
                Self::Between(key1, key2, key3)
            }
            b'+' | b'-' => {
                let x = parser.parse_isize().unwrap() as i32;
                parser.cur += 1;
                let y = parser.parse_isize().unwrap() as i32;
                assert_eq!(
                    &parser.bytes[parser.cur..parser.cur + 6],
                    " from ".as_bytes()
                );
                parser.cur += 6;
                let key2 = key_to_id(&parser.parse_alphabetic().unwrap());
                Self::Vector(key1, x, y, key2)
            }
            _ => panic!(),
        }
    }
}

fn solve(key: Location, rules: &[Rule], used: &mut [bool]) -> Option<(i32, i32)> {
    for (i, r) in rules.iter().enumerate() {
        if !used[i] {
            match *r {
                Rule::Between(a, b, c) if a == key => {
                    used[i] = true;
                    if let Some((x1, y1)) = solve(b, rules, used) {
                        if let Some((x2, y2)) = solve(c, rules, used) {
                            return Some(((x1 + x2) / 2, (y1 + y2) / 2));
                        }
                    }
                    used[i] = false;
                }
                Rule::Between(a, b, c) if b == key => {
                    used[i] = true;
                    if let Some((x1, y1)) = solve(a, rules, used) {
                        if let Some((x2, y2)) = solve(c, rules, used) {
                            return Some((2 * x1 - x2, 2 * y1 - y2));
                        }
                    }
                    used[i] = false;
                }
                Rule::Between(a, b, c) if c == key => {
                    used[i] = true;
                    if let Some((x1, y1)) = solve(a, rules, used) {
                        if let Some((x2, y2)) = solve(b, rules, used) {
                            return Some((2 * x1 - x2, 2 * y1 - y2));
                        }
                    }
                    used[i] = false;
                }
                Rule::Vector(dst, x, y, src) if dst == key => {
                    used[i] = true;
                    if let Some((x1, y1)) = solve(src, rules, used) {
                        return Some((x1 + x, y1 + y));
                    }
                    used[i] = false;
                }
                Rule::Vector(dst, x, y, src) if src == key => {
                    used[i] = true;
                    if let Some((x1, y1)) = solve(dst, rules, used) {
                        return Some((x1 - x, y1 - y));
                    }
                    used[i] = false;
                }
                Rule::At(src, x, y) if src == key => return Some((x, y)),
                _ => {}
            }
        }
    }
    None
}

fn run(input: &str) -> String {
    let mut parser = Parser::from_input(&input);
    parser.skip_whitespace();
    let mut rules = vec![];
    while !parser.eof() {
        let rule = Rule::parse(&mut parser);
        rules.push(rule);
        parser.skip_whitespace();
    }
    let mut used = vec![false; rules.len()];
    let (x, y) = solve(key_to_id("SHOVEL"), &rules, &mut used).unwrap();
    format!("{},{}", x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"),
            "10185,13797"
        )
    }
}
