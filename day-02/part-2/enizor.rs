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
const LUT_COLORS: [i8; 32] = make_lut_colors();

const fn make_lut_colors() -> [i8; 32] {
    let mut res = [0i8; 32];
    res[(b'r' - b'a') as usize] = 0;
    res[(b'o' - b'a') as usize] = 1;
    res[(b'y' - b'a') as usize] = 2;
    res[(b'g' - b'a') as usize] = 3;
    res[(b'b' - b'a') as usize] = 4;
    res[(b'v' - b'a') as usize] = 5;
    res
}

/*
 * Since the optimal order of colors is rvbgyo, and each entry in that color will give
 *  1. distance from previous color for the 1st entry
 *  2. 6 for each remaining entry (execpt for red as we start with it)
 *
 * we can optimize the calc to depend only on:
 *   - which set of colors the input has (probably all of them) to compute 1. , the color jumps
 *   - the complete data size to compute 2
 * => as soon as the full set of colors is reached, we can stop reading the input.
 *
 * we can pre-generate a table that maps the set of colors (as a 6-bit integer) to the sum of color jumps,
 * and add to that (data size - nb of colors not red)*6 ;
 */

const LUT_JUMP_SIZE: usize = 1 << 6;
const LUT_JUMPS: [u32; LUT_JUMP_SIZE] = compute_lut_jumps();

const fn compute_lut_jumps() -> [u32; LUT_JUMP_SIZE] {
    let mut x = 1;
    let mut res = [0u32; LUT_JUMP_SIZE];
    while x < LUT_JUMP_SIZE {
        let mut color = 6;
        let mut new_color = 6;
        while new_color > 1 {
            new_color -= 1;
            if x & (1 << new_color) > 0 {
                res[x] += 6 + new_color - color;
                color = new_color;
            }
        }
        x += 1;
    }
    res
}

fn run(input: &str) -> u32 {
    let data = input.trim().as_bytes();
    let mut found_colors = 0;
    for b in data {
        if b.is_ascii_lowercase() {
            found_colors |= 1 << LUT_COLORS[(b - b'a') as usize];
            if found_colors == 0b111111 {
                break;
            }
        }
    }
    LUT_JUMPS[found_colors] + (data.len() as u32 - (found_colors & (!1)).count_ones()) * 6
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
