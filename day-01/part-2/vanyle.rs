use std::collections::HashMap;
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
    let mut occurences: HashMap<u32, u32> = HashMap::new();
    for line in input.split("\n") {
        let l = line.parse::<u32>().unwrap();
        occurences.entry(l).and_modify(|i| *i += 1).or_insert(1);
    }
    let mut as_vec = occurences.iter().collect::<Vec<(&u32, &u32)>>();
    as_vec.sort_by(|(_, v1), (_, v2)| (**v1).cmp(*v2));

    (as_vec[0].0 * as_vec[1].0 * as_vec[2].0) as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }
}
