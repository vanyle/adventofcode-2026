use std::collections::HashMap;
use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn run(input: &str) -> isize {
    let map = HashMap::from([
        (b'r', 0),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ]);

    let mut distance = 0;
    let mut cycle_pos = 0; // red

    for i in input.bytes() {
        let target = map.get(&i).unwrap();
        let advance = i32::rem_euclid(target - cycle_pos, 6);
        if advance == 0 {
            distance += 6;
        } else {
            distance += advance;
        }
        cycle_pos = *target;
    }

    distance as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("obbvb"), 16)
    }
}
