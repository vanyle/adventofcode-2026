use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

const fn build_map() -> [i8; 226] {
    let a: [u8; 6] = *b"roygbv";
    let mut result = [0; _];

    let mut i = 0;
    while i < a.len() {
        result[(a[i] - b'?') as usize] = i as i8;
        i += 1;
    }

    result
}

fn run(input: &str) -> isize {
    let mut instruction_counter = 0;
    const MAP: [i8; 226] = build_map();

    for line in input.split("\n") {
        let line = line.as_bytes();
        let mut attempt_that_worked = 0;

        let mut distinct_colors: u8 = 0;
        for c in line {
            distinct_colors |= ((*c != b'?') as u8) << MAP[(*c - b'?') as usize]
        }
        let ones = distinct_colors.count_ones();
        if ones <= 1 {
            instruction_counter += 1;
            continue;
        }

        for attempt in (ones as usize)..line.len() {
            let mut attempt_ok = true;
            'outer: for base in 0..attempt {
                let mut base_char = line[base];
                let mut idx = base;
                while idx < line.len() {
                    if base_char == b'?' {
                        base_char = line[idx];
                    } else if base_char != line[idx] && line[idx] != b'?' {
                        attempt_ok = false;
                        break 'outer;
                    }
                    idx += attempt;
                }
            }
            if attempt_ok {
                attempt_that_worked = attempt;
                break;
            }
        }

        if attempt_that_worked == 0 {
            instruction_counter += line.len()
        } else {
            instruction_counter += attempt_that_worked;
        }
    }
    instruction_counter as isize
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
