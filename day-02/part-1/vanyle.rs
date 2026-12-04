use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

const fn build_map() -> [i8; 26] {
    let a: [u8; 6] = *b"roygbv";
    let mut result: [i8; 26] = [0; _];

    let mut i = 0;
    while i < a.len() {
        result[(a[i] - b'a') as usize] = i as i8;
        i += 1;
    }

    result
}

fn run(input: &str) -> isize {
    let mut distance: i32 = 0;
    let mut cycle_pos = 0; // red
    const MAP: [i8; 26] = build_map();

    for i in input.bytes() {
        let target = MAP[(i - b'a') as usize];
        let advance = i8::rem_euclid(target - cycle_pos, 6);
        if advance == 0 {
            distance += 6;
        } else {
            distance += advance as i32;
        }
        cycle_pos = target;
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
