use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

// Grab the first valid isize in the input
fn extract_isize(input: &str) -> isize {
    let mut result = 0;
    let mut flip = false;
    for c in input.bytes() {
        if c == b'-' {
            flip = true;
        }
        if c.is_ascii_digit() {
            result *= 10;
            result += (c - b'0') as isize;
        }
    }
    if flip {
        result *= -1;
    }
    result
}

fn run(input: &str) -> isize {
    let mut acc: isize = 2026;
    // acc = %d + acc (if acc > 41224044319887)
    for line in input.split("\n") {
        let formula = if line.contains("if") {
            let (formula, condition) = line.split_once(" if ").unwrap();
            // condition = acc (<|>) (sign)%d
            let is_greater = condition.contains(">");
            let compared_to = extract_isize(condition);

            if is_greater && acc <= compared_to {
                continue;
            }
            if !is_greater && acc >= compared_to {
                continue;
            }
            formula
        } else {
            line
        };
        // formula := acc = (acc|number) (+|-) (acc|number)
        let formula = &formula["acc = ".len()..formula.len()];
        let is_plus = formula.contains(" + ");
        let (lhs, rhs) = if is_plus {
            formula.split_once(" + ").unwrap()
        } else {
            formula.split_once(" - ").unwrap()
        };

        let mut new_value = if rhs == "acc" {
            acc
        } else {
            extract_isize(rhs)
        };
        if !is_plus {
            new_value *= -1;
        }

        if lhs == "acc" {
            new_value += acc;
        } else {
            new_value += extract_isize(lhs);
        }

        acc = new_value;
    }

    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359"),
            3545
        )
    }
}
