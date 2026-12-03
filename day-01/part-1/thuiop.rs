use std::env::args;
use std::fmt::Debug;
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
    
    let split = input
        .split("\n")
        .map(|val| { val.parse::<usize>().unwrap() });

    let mut counts: Vec<isize> = vec![0;1000];
    for x in split {
        counts[x] += 1;
    }

    let mut a: Vec<(&isize,usize)> = 
        counts
        .iter()
        .zip(0..1000)
        .filter(|e| {*e.0 != 0})
        .collect();

    a.sort_by_key(|e| e.0);

    a
    .last_chunk::<3>()
    .unwrap()
    .into_iter()
    .map(|e| e.1)
    .reduce(|a,b| { a*b })
    .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }
}
