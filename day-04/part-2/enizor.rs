use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

const UNROLL: usize = 4;

fn run(input: &str) -> usize {
    let mut conflicts = vec![];
    let mut len = 1;
    while len < input.len() {
        conflicts.clear();
        conflicts.resize((len + UNROLL + 1) * UNROLL, 0u8);
        let mut i = 0;
        let mut failed_offsets = 0;
        for &b in input.as_bytes() {
            match b {
                b'a'..=b'z' => {
                    for offset in 0..UNROLL {
                        let lc = len + offset;
                        let c = &mut conflicts[offset + UNROLL * (i % lc)];
                        if *c > 0 && *c != b {
                            failed_offsets |= 1 << offset;
                        } else {
                            *c = b;
                        }
                    }
                    if failed_offsets == ((1 << UNROLL) - 1) {
                        break;
                    }
                    i += 1;
                }
                b'?' => i += 1,
                _ => {}
            }
        }
        if failed_offsets != ((1 << UNROLL) - 1) {
            for offset in 0..UNROLL {
                if failed_offsets & (1 << offset) == 0 {
                    return len + offset;
                }
            }
        }
        len += UNROLL;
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
