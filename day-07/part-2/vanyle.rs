use std::collections::BTreeMap;
use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

// ------------ EQUATION SOLVER -------------

#[derive(Debug)]
enum Term<'a> {
    Var(&'a str, i32),
    Const(i32),
}

fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn push_row<'a>(
    buckets: &mut BTreeMap<(bool, &'a str), Vec<(BTreeMap<(bool, &'a str), i32>, i32)>>,
    // ((is_target, name) -> matrix entry , rhs)
    (mut row, rhs): (BTreeMap<(bool, &'a str), i32>, i32),
) {
    row.retain(|_, c| *c != 0);
    let Some((&lead, _)) = row.first_key_value() else {
        unreachable!();
    };
    let common_g = row.values().fold(rhs, |g, &c| gcd(g, c));
    row.values_mut().for_each(|c| *c /= common_g);
    buckets.entry(lead).or_default().push((row, rhs / common_g));
}

fn solve_for_target<'a>(equations: Vec<(&'a str, Vec<Term<'a>>)>, target: &str) -> i32 {
    let key = |v: &'a str| (v == target, v);
    let mut buckets = BTreeMap::new();
    for (lhs, terms) in equations {
        let mut row = BTreeMap::from([(key(lhs), 1)]);
        let mut rhs = 0;
        for t in terms {
            match t {
                Term::Var(v, c) => *row.entry(key(v)).or_default() -= c,
                Term::Const(c) => rhs += c,
            }
        }
        push_row(&mut buckets, (row, rhs));
    }

    while let Some(((is_target, _), mut rows)) = buckets.pop_first() {
        let (pivot, pivot_rhs) = rows.pop().unwrap();
        let a = *pivot.values().next().unwrap();
        for (mut row, rhs) in rows {
            let b = *row.values().next().unwrap();
            row.values_mut().for_each(|c| *c *= a);
            for (k, c) in &pivot {
                *row.entry(*k).or_default() -= c * b;
            }
            push_row(&mut buckets, (row, rhs * a - pivot_rhs * b));
        }
        if is_target {
            return (pivot_rhs % a == 0).then(|| pivot_rhs / a).unwrap();
        }
    }
    unreachable!();
}

// -------------------------

pub fn parse_signed_i32(s: &str) -> i32 {
    let bytes = s.as_bytes();
    let neg = bytes[0] == b'-';
    let mut acc: i32 = 0;

    for &b in &bytes[1..] {
        acc = acc * 10 + i32::from(b - b'0');
    }

    if neg { -acc } else { acc }
}

fn run(input: &str) -> String {
    // DSCG is +54,-20 from HC
    // R is between RW and NJ
    // WPMNWF is at 18535,11908

    let mut equations_x = Vec::new();
    let mut equations_y = Vec::new();

    // Find X connected component and trim irrelevant bits??

    for line in input.split("\n") {
        let (location, description) = line.split_once(" is ").unwrap();
        match description {
            s if s.starts_with("between") => {
                let (left, right) = s["between ".len()..s.len()].split_once(" and ").unwrap();
                // location = (left+right)/2 <=> 2 location = left + right <=> left = 2 location - right
                equations_x.push((left, vec![Term::Var(location, 2), Term::Var(right, -1)]));
                equations_y.push((left, vec![Term::Var(location, 2), Term::Var(right, -1)]));
            }
            s if s.starts_with("at ") => {
                let (x, y) = s["at ".len()..s.len()].split_once(",").unwrap();
                let x = x.parse().unwrap();
                let y = y.parse().unwrap();
                equations_x.push((location, vec![Term::Const(x)]));
                equations_y.push((location, vec![Term::Const(y)]));
            }
            s => {
                let (pos, relative) = s.split_once(" from ").unwrap();
                let (relx, rely) = pos.split_once(",").unwrap();
                let relx = parse_signed_i32(relx);
                let rely = parse_signed_i32(rely);
                equations_x.push((location, vec![Term::Var(relative, 1), Term::Const(relx)]));
                equations_y.push((location, vec![Term::Var(relative, 1), Term::Const(rely)]));
            }
        }
    }

    let x_val = solve_for_target(equations_x, "X");
    let y_val = solve_for_target(equations_y, "X");

    format!("{},{}", x_val, y_val)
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
X is between F and C
F is at 9960,13817
D is between E and B"),
            "10185,13797"
        )
    }
}
