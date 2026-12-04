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
    // Your code goes here
    let now = Instant::now();

    let mut arr: Vec<isize> = vec![0;6];
    for char in input.chars().into_iter() {
        let index = match char {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => panic!()
        };
        arr[index] += 1;
    }

    let mut distance: isize = 0;
    let mut prev = 0;
    for i in 0..6 {
        if arr[i] != 0 {
            distance += (arr[i])*6 - (i - prev) as isize;
            prev = i;
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }
}
