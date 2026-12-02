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

fn run(input: &str) -> usize {
    let mut parser = Parser::from_input(&input);
    let mut histogram = vec![u32::MAX; 1024];
    parser.skip_whitespace();
    while let Some(val) = parser.parse_usize() {
        if val >= histogram.len() {
            histogram.resize(val + 1, 0);
        }
        histogram[val] = histogram[val].wrapping_add(1);
        parser.skip_whitespace();
    }
    // three least common
    let mut x = (0, u32::MAX);
    let mut y = (0, u32::MAX);
    let mut z = (0, u32::MAX);
    for (id, &count) in histogram.iter().enumerate() {
        if count < z.1 {
            if count > y.1 {
                z = (id, count);
            } else {
                z = y;
                if count > x.1 {
                    y = (id, count);
                } else {
                    y = x;
                    x = (id, count);
                }
            }
        }
    }
    x.0 * y.0 * z.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"),
            193050
        )
    }
}
