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
    // reorder input to put it in the order r,v,b,g,y,o
    let mut counters = [0, 0, 0, 0, 0, 0];
    for i in input.bytes() {
        counters[0] += (i == b'r') as i32;
        counters[1] += (i == b'o') as i32;
        counters[2] += (i == b'y') as i32;
        counters[3] += (i == b'g') as i32;
        counters[4] += (i == b'b') as i32;
        counters[5] += (i == b'v') as i32;
    }

    let mut distance = counters[0] * 6;
    let mut cycle_pos = 0;

    for (times, target) in [
        (counters[5], 5),
        (counters[4], 4),
        (counters[3], 3),
        (counters[2], 2),
        (counters[1], 1),
    ] {
        if times > 0 {
            distance += i32::rem_euclid(target - cycle_pos, 6);
            distance += (times - 1) * 6;
            cycle_pos = target;
        }
    }

    distance as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        // The program rybryb could be rearranged into rrbbyy, giving a total distance of 32.
        assert_eq!(run("rybryb"), 32);
        // The program vrvbvg could be rearranged into rvvvbg, a total distance of 33.
        assert_eq!(run("vrvbvg"), 33);
        // The program groovyyoyo could be rearranged for a total distance of 55.
        assert_eq!(run("groovyyoyo"), 55);
        // The program roygbvroygbvroygbv could be rearranged for a total distance of 103.
        assert_eq!(run("roygbvroygbvroygbv"), 103);
    }
}
