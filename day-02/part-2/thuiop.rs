use std::cmp::max;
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
    // Your code goes here
    let mut maxi = 0;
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
        maxi = max(maxi, index);
        if maxi == 5 {
            break;
        }
    }

    6*input.len()-maxi
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("o"), 1);
        assert_eq!(run("vgby"), 20);
        assert_eq!(run("ygb"), 14);
    }
}
