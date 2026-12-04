use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}
fn run(input: &str) -> usize {
    let mut conflicts = Vec::with_capacity(2048);
    for len in 1..input.len() {
        conflicts.clear();
        conflicts.resize(len, 0u8);
        let mut valid = true;
        let mut i = 0;
        for cur in 0..input.as_bytes().len() {
            let b = input.as_bytes()[cur];
            match b {
                b'a'..=b'z' => {
                    if conflicts[i % len] > 0 && conflicts[i % len] != b {
                        valid = false;
                        break;
                    } else {
                        conflicts[i % len] = b;
                    }
                    i += 1;
                }
                b'?' => i += 1,
                _ => {}
            }
        }
        if valid {
            return len;
        } else {
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"),
            16
        )
    }
}
