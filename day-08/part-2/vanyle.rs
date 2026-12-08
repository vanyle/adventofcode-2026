use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn run(input: &str) -> String {
    let mut lines = input.splitn(3, '\n');
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, pwd_start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, pwd_length) = lines.next().unwrap().split_once(": ").unwrap();
    let seed = seed.as_bytes();
    let pwd_start = pwd_start.parse::<usize>().unwrap() + 100000000000000;
    let pwd_length = pwd_length.parse::<usize>().unwrap();

    fn undo_indexing(seed: &[u8], mut index: usize) -> u8 {
        let len = seed.len();
        while index >= len {
            let m = index - len;
            // Reverse the step indexing:
            // After steps, length = seed_length + step*(step+1)/2
            // So, to know the current step: m = s*(s+1)/2 => s = (-1 + sqrt(1+8m)) / 2
            let mut step = ((((8 * m + 1) as f64).sqrt() - 1.) / 2.) as usize;

            // Compare the actual value of step to m to know if we rounded properly.
            while step * (step + 1) / 2 > m {
                step -= 1;
            }
            while (step + 1) * (step + 2) / 2 <= m {
                step += 1;
            }
            // where is this character in the block
            let offset = m - step * (step + 1) / 2;
            // index got written from s[step..2step], at 2step - offset to be exact.
            index = 2 * step - offset;
        }
        seed[index]
    }

    let buffer: Vec<u8> = (0..pwd_length)
        .map(|i| undo_indexing(seed, pwd_start - 1 + i))
        .collect();
    String::from_utf8_lossy(&buffer).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("Seed: abcde
Password start: 60
Password length: 8"),
            "edebcaac"
        )
    }
}
