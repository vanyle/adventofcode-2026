use std::collections::HashMap;
use std::env::args;
use std::time::Instant;

use crate::LocationDescriptor::{Explicit, Midpoint, Relative};

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Debug)]
enum LocationDescriptor<'a> {
    Explicit(u32, u32),
    Relative(&'a str, i32, i32),
    Midpoint(&'a str, &'a str),
}

pub fn parse_signed_i32(s: &str) -> i32 {
    let bytes = s.as_bytes();
    let neg = bytes[0] == b'-';
    let mut acc: i32 = 0;

    for &b in &bytes[1..] {
        acc = acc * 10 + i32::from(b - b'0');
    }

    if neg { -acc } else { acc }
}

fn find_position<'a>(
    location: &'a str,
    map: &'a HashMap<&'a str, LocationDescriptor>,
    cache: &mut HashMap<&'a str, (i32, i32)>,
) -> (i32, i32) {
    if let Some(position) = cache.get(location) {
        return *position;
    }
    let description = map.get(location).unwrap();
    let pos = match description {
        Explicit(x, y) => (*x as i32, *y as i32),
        Relative(loc, x, y) => {
            let result = find_position(loc, map, cache);
            (result.0 + x, result.1 + y)
        }
        Midpoint(loc1, loc2) => {
            let loc1pos = find_position(loc1, map, cache);
            let loc2pos = find_position(loc2, map, cache);
            ((loc1pos.0 + loc2pos.0) / 2, (loc1pos.1 + loc2pos.1) / 2)
        }
    };
    {
        cache.insert(location, pos);
    }
    pos
}

fn run(input: &str) -> String {
    let mut locations: HashMap<&str, LocationDescriptor> = HashMap::new();
    // DSCG is +54,-20 from HC
    // R is between RW and NJ
    // WPMNWF is at 18535,11908
    for line in input.split("\n") {
        let (location, description) = line.split_once(" is ").unwrap();
        let description = match description {
            s if s.starts_with("between") => {
                let (left, right) = s["between ".len()..s.len()].split_once(" and ").unwrap();
                Midpoint(left, right)
            }
            s if s.starts_with("at ") => {
                let (x, y) = s["at ".len()..s.len()].split_once(",").unwrap();
                Explicit(x.parse().unwrap(), y.parse().unwrap())
            }
            s => {
                let (pos, relative) = s.split_once(" from ").unwrap();
                let (relx, rely) = pos.split_once(",").unwrap();
                Relative(relative, parse_signed_i32(relx), parse_signed_i32(rely))
            }
        };
        locations.insert(location, description);
    }

    let mut cache = HashMap::new();
    let pos = find_position("SHOVEL", &locations, &mut cache);
    format!("{},{}", pos.0, pos.1)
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
