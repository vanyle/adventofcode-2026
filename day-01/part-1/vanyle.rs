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
        let mut occurences: [u8; 1000] = [0; _]; // fits in L1 cache imo
        let bytes = input.as_bytes();

        // Input is made of 3 digit numbers + \n
        for i in (0..bytes.len()).step_by(4) {
            // (c1 - '0') * 100 + (c2 - '0' * 10) + (c3 - '0')
            let inp = (bytes[i] as u16 * 100 + bytes[i + 1] as u16 * 10 + bytes[i + 2] as u16)
                - (b'0' as u16 * 111);
            occurences[inp as usize] = occurences[inp as usize].unchecked_add(1);
        }

        // No number is present more than 9 times in the inputs (in theory 8 works, but I don't trust it).
        const FREQ_TABLE_SIZE: usize = 9;

        let mut freq_table: [u32; FREQ_TABLE_SIZE] = [1; _];
        (0..occurences.len()).for_each(|idx| {
            let occurence = occurences[idx];
            if occurence > 0 {
                // works because the numbers appearing the most time are 'unique' (there is no ambiguite)
                freq_table[occurence as usize] *= idx as u32;
            }
        });

        // Multiply and stop as soon as 3 numbers have been multiplied aka result >= 100*100*100
        let mut result = 1;
        for i in freq_table.iter().rev() {
            result *= i;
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

    #[test]
    fn run_test() {
        let input = "
157
157
155
157
176
178
157
145
143
178
143
176
143
178
157
145
157
176
143
143
176
        "
        .trim();

        assert_eq!(run(input), 3951376)
    }
}
