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
    as_vec.sort_by(|(_, v1), (_, v2)| (**v2).cmp(*v1));

    (as_vec[0].0 * as_vec[1].0 * as_vec[2].0) as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        let input = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
        "
        .trim();

        assert_eq!(run(input), 186276)
    }
}
