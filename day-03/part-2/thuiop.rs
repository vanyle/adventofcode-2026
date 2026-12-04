use std::env::args;
use std::ops::{Add, Sub};
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Debug, Copy, Clone, PartialEq)]
struct Point {
    x: isize,
    y: isize
}

impl Add for Point {
   type Output = Self;

   fn add(self: Self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
   }
}

impl Sub for Point {
   type Output = Self;

   fn sub(self: Self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
   }
}

fn run(input: &str) -> isize {
    // Your code goes here
    let mut count = 0;
    let len: isize = input.lines().next().unwrap().len().try_into().unwrap();
    let trees: Vec<_> = 
        input
        .bytes()
        .into_iter()
        .zip(0isize..)
        .filter(
            |(v,_)| *v == '#' as u8
        )
        .map(
            |(_,i)| Point {x: i % (len+1),y: i / (len+1)}
        )
        .collect();
    for k in 0..trees.len() {
        for l in k+1..trees.len() {
            let tree1 = &trees[k];
            let tree2 = &trees[l];
            let vector = *tree2 - *tree1;
            if vector.x <= 0 {
                continue
            }
            let vector_orth = Point { x: -vector.y, y: vector.x }; 
            let tree3 = *tree1 + vector_orth;
            let tree4 = *tree2 + vector_orth;
            if !(tree3.x < 0 || tree3.y >= len || tree4.x < 0 || tree4.y >= len) {
                let index3: usize = (tree3.x + (len+1)*(tree3.y)).try_into().unwrap();
                let index4: usize = (tree4.x + (len+1)*(tree4.y)).try_into().unwrap();
                if     input.as_bytes()[index3] == '#' as u8 
                    && input.as_bytes()[index4] == '#' as u8 {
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
