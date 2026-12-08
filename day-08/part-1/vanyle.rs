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
    let pwd_start = pwd_start.parse::<usize>().unwrap();
    let pwd_length = pwd_length.parse::<usize>().unwrap();

    fn undo_indexing(seed: &[u8], mut index: usize) -> u8 {
        let len = seed.len();
        while index >= len {
            let m = index - len;
            let mut step = ((((8 * m + 1) as f64).sqrt() - 1.) / 2.) as usize;
            while step * (step + 1) / 2 > m {
                step -= 1;
            }
            while (step + 1) * (step + 2) / 2 <= m {
                step += 1;
            }
            let offset = m - step * (step + 1) / 2;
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
            "dceacbed"
        )
    }
}
