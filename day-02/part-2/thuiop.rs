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
    let mut input_array: Vec<_> = input.chars().into_iter().map(|l| match l{
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!()
    }).collect();
    input_array.sort();

    let mut current_pos = 6;
    let mut distance = 0;
    for num in input_array.iter().rev() {
        let diff = num - current_pos;
        distance += diff + (diff <= 0) as isize * 6;
        current_pos = *num;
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
