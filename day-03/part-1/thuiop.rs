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
    let mut count = 0;
    let len = input.lines().next().unwrap().len();
    for (i,line) in input.lines().enumerate() {
        let indexes: Vec<usize> = (0..len).filter(|&k| line.as_bytes()[k] == '#' as u8).collect();
        for k in 0..indexes.len() {
            for l in k+1..indexes.len() {
                let index1 = indexes[k];
                let index2 = indexes[l];
                let diff = index2-index1;
                if index2 + (len+1)*(diff+i) > input.len() {
                    continue
                }
                if     input.as_bytes()[index1 + (len+1)*(diff+i)] == '#' as u8 
                    && input.as_bytes()[index2 + (len+1)*(diff+i)] == '#' as u8 {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }
}
