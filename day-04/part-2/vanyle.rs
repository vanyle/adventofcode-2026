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
    // Can be optimize to not require this copy at the start.
    let stripped = input.replace('\n', "");
    let mut instruction_counter = 0;

    let mut attempt_that_worked = 0;
    for attempt in 1..stripped.len() {
        let mut constraints = vec![b'0'; attempt];
        let mut attempt_ok = true;
        for (idx, character) in stripped.as_bytes().iter().enumerate() {
            if *character == b'?' {
                continue;
            } else {
                let constraint = &mut constraints[usize::rem_euclid(idx, attempt)];
                if *constraint == b'0' {
                    *constraint = *character;
                } else if *constraint != *character {
                    // attempt failed.
                    attempt_ok = false;
                    break;
                }
            }
        }
        if attempt_ok {
            attempt_that_worked = attempt;
            break;
        }
    }

    if attempt_that_worked == 0 {
        instruction_counter += stripped.len()
    } else {
        instruction_counter += attempt_that_worked;
    }
    instruction_counter as isize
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
