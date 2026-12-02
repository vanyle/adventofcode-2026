use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

// pattern: roygbv
const LUT: [i8; 26] = make_lut();

const fn make_lut() -> [i8; 26] {
    let mut res = [0i8; 26];
    res[(b'r' - b'a') as usize] = 0;
    res[(b'o' - b'a') as usize] = 1;
    res[(b'y' - b'a') as usize] = 2;
    res[(b'g' - b'a') as usize] = 3;
    res[(b'b' - b'a') as usize] = 4;
    res[(b'v' - b'a') as usize] = 5;
    res
}

fn run(input: &str) -> u32 {
    let mut histogram = [0u32; 6];
    for b in input.as_bytes() {
        if b.is_ascii_lowercase() {
            histogram[LUT[(b - b'a') as usize] as usize] += 1;
        }
    }
    // first get all reds
    let mut travel = histogram[0] * 6;
    let mut color = 6;
    // get remaining colors in "descending" order
    for c in 0..5u32 {
        let new_color = 5 - c;
        if histogram[new_color as usize] > 0 {
            travel += 6 + new_color - color;
            color = new_color;
            travel += (histogram[new_color as usize] - 1) * 6;
        }
    }
    travel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("rybryb"), 32);
        assert_eq!(run("rvvvbg"), 33);
        assert_eq!(run("groovyyoyo"), 55);
        assert_eq!(run("roygbvroygbvroygbv"), 103);
    }
}
