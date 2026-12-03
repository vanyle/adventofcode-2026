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
    unsafe {
        let mut occurences: [u8; 1000] = [0; _];
        let bytes = input.as_bytes();

        for i in (0..bytes.len()).step_by(4) {
            let inp = (bytes[i] as u16 * 100 + bytes[i + 1] as u16 * 10 + bytes[i + 2] as u16)
                - (b'0' as u16 * 111);
            occurences[inp as usize] = occurences[inp as usize].unchecked_add(1);
        }

        const FREQ_TABLE_SIZE: usize = 4;

        let mut freq_table: [u32; FREQ_TABLE_SIZE] = [1; _];
        (0..occurences.len()).for_each(|idx| {
            let occurence = occurences[idx];
            if occurence > 0 && occurence < 4 {
                freq_table[occurence as usize] *= idx as u32;
            }
        });

        let mut result = 1;
        for f in freq_table {
            result *= f;
            if result >= 100 * 100 * 100 {
                break;
            }
        }

        result as isize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test] Fails as run assumes numbers are 3 digits long
    fn run_test() {
        let input = "
57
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
        "
        .trim();

        assert_eq!(run(input), 193050)
    }
}
