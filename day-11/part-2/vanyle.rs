use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Clone, Copy, Debug)]
struct Instruction {
    condition: Option<(bool, isize)>,
    flip_acc: i8, // +1 or -1
    to_add: isize,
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
    let mut instructions = Vec::new();

    for line in input.split("\n") {
        let (formula, condition) = if line.contains("if") {
            let (formula, condition) = line.split_once(" if ").unwrap();
            // condition = acc (<|>) (sign)%d
            let is_greater = condition.contains(">");
            let compared_to = extract_isize(condition);
            (formula, Some((is_greater, compared_to)))
        } else {
            (line, None)
        };

        // formula := acc = (acc|number) (+|-) (acc|number)
        let formula = &formula["acc = ".len()..formula.len()];
        let is_plus = formula.contains(" + ");
        let (lhs, rhs) = if is_plus {
            formula.split_once(" + ").unwrap()
        } else {
            formula.split_once(" - ").unwrap()
        };

        let flip_acc = if lhs == "acc" || is_plus { 1 } else { -1 };
        let to_add = if lhs == "acc" {
            extract_isize(rhs) * if is_plus { 1 } else { -1 }
        } else {
            extract_isize(lhs)
        };
        instructions.push(Instruction {
            condition,
            flip_acc,
            to_add,
        });
    }

    const BOUND: isize = 1_000_000_000_000_000_000;
    // (low, high, count)
    // Numbers between -bound and +bound have 1 antecedent
    let mut ranges: Vec<(isize, isize, isize)> = vec![(-BOUND, BOUND, 1)];

    for instruction in instructions.iter() {
        // x = a * (is_flipped {-1} else {1}) + b
        let apply = |low: isize, high: isize| {
            if instruction.flip_acc == 1 {
                (low + instruction.to_add, high + instruction.to_add)
            } else {
                (instruction.to_add - high, instruction.to_add - low)
            }
        };

        let mut new_ranges = Vec::with_capacity(ranges.len() * 2);
        for &(low, high, count) in &ranges {
            // (op, noop), empty if low > high
            let (op_range, noop_range) = match instruction.condition {
                None => ((low, high), (1, 0)),
                Some((true, compared_to)) => (
                    (low.max(compared_to + 1), high),
                    (low, high.min(compared_to)),
                ),
                Some((false, compared_to)) => (
                    (low, high.min(compared_to - 1)),
                    (low.max(compared_to), high),
                ),
            };
            if op_range.0 <= op_range.1 {
                let (new_low, new_high) = apply(op_range.0, op_range.1);
                new_ranges.push((new_low, new_high, count));
            }
            if noop_range.0 <= noop_range.1 {
                new_ranges.push((noop_range.0, noop_range.1, count));
            }
        }
        ranges = merge_ranges(new_ranges);
    }

    ranges
        .iter()
        .filter(|(low, high, _)| *low <= 2026 && 2026 <= *high)
        .map(|(_, _, count)| count)
        .sum()
}

fn merge_ranges(ranges: Vec<(isize, isize, isize)>) -> Vec<(isize, isize, isize)> {
    let mut integration_marker: Vec<(isize, isize)> = Vec::with_capacity(ranges.len() * 2);
    // derive
    for (low, high, count) in ranges {
        integration_marker.push((low, count));
        integration_marker.push((high + 1, -count));
    }
    integration_marker.sort_unstable_by_key(|e| e.0);

    let mut result: Vec<(isize, isize, isize)> = Vec::new();
    let mut current_count = 0;
    let mut i = 0;
    // integrate
    while i < integration_marker.len() {
        let low = integration_marker[i].0;
        while i < integration_marker.len() && integration_marker[i].0 == low {
            current_count += integration_marker[i].1;
            i += 1;
        }
        if i == integration_marker.len() {
            break;
        }
        let high = integration_marker[i].0 - 1;
        if current_count == 0 {
            continue;
        }
        match result.last_mut() {
            Some(last) if last.1 + 1 == low && last.2 == current_count => last.1 = high,
            _ => result.push((low, high, current_count)),
        }
    }
    result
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
            40
        )
    }
}
