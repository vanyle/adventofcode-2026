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
const LUT_COLORS: [u8; 32] = make_lut_colors();

const fn make_lut_colors() -> [u8; 32] {
    let mut res = [0u8; 32];
    res[(b'r' - b'a') as usize] = 0;
    res[(b'o' - b'a') as usize] = 1;
    res[(b'y' - b'a') as usize] = 2;
    res[(b'g' - b'a') as usize] = 3;
    res[(b'b' - b'a') as usize] = 4;
    res[(b'v' - b'a') as usize] = 5;
    res
}

fn run(input: &str) -> usize {
    let mut res = 0;
    let mut conflicts = Vec::with_capacity(32);
    for line in input.trim().lines() {
        let line_len = line.as_bytes().len();
        let mut found_colors = 0u32;
        for b in line.as_bytes() {
            match b {
                b'a'..=b'z' => {
                    found_colors |= 1 << LUT_COLORS[(b - b'a') as usize];
                }
                b'?' => {}
                _ => panic!("Unexpected input!"),
            }
        }
        if found_colors.count_ones() <= 1 {
            res += 1;
            continue;
        }

        if found_colors.count_ones() as usize == line_len {
            res += line_len;
            continue;
        }

        let mut valid = true;
        for len in found_colors.count_ones() as usize..line_len {
            conflicts.clear();
            conflicts.resize(len, 0u8);
            valid = true;
            for (i, b) in line.as_bytes().iter().enumerate() {
                match b {
                    b'a'..=b'z' => {
                        if conflicts[i % len] > 0 && conflicts[i % len] != *b {
                            valid = false;
                            break;
                        } else {
                            conflicts[i % len] = *b;
                        }
                    }
                    b'?' => {}
                    _ => unreachable!(),
                }
            }
            if valid {
                res += len;
                break;
            }
        }
        if !valid {
            res += line_len;
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"),
            16
        )
    }
}
