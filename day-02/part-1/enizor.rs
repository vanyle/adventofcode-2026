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

fn run(input: &str) -> isize {
    let mut color = 0;
    let mut travel = 0;
    for b in input.as_bytes() {
        if b.is_ascii_lowercase() {
            let new_color = LUT[(b - b'a') as usize];
            let step = new_color - color;
            travel += (new_color - color) as isize;
            if step <= 0 {
                travel += 6;
            }
            color = new_color;
        }
    }
    travel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("obbvb"), 16);
        assert_eq!(run("roygbv"), 11);
        assert_eq!(run("vbgyor"), 30);
        assert_eq!(run("vvvvvv"), 35);
    }
}
