use std::env::args;
use std::time::Instant;

use aoc::enizor::parser::Parser;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Debug, Clone, Copy)]
struct Node {
    neighbors: [u16; 4],
}

impl Node {
    fn link(&mut self, other: usize) {
        for n in self.neighbors.iter_mut() {
            if *n == u16::MAX {
                *n = other as u16;
                break;
            }
        }
    }
    fn is_corner(&self) -> bool {
        self.neighbors[1] != u16::MAX && self.neighbors[2] == u16::MAX
    }
    fn diag_intersect(&self, other: Self, not: u16) -> u16 {
        for n in self.neighbors {
            if n != not {
                for m in other.neighbors {
                    if n == m {
                        return n;
                    }
                }
            }
        }
        panic!("No intersection found!")
    }
    fn tridiag_except(&self, pair: (u16, u16)) -> (u16, u16) {
        debug_assert!(self.neighbors[3] != u16::MAX);
        let mut i = 0;
        let mut res = (0, 0);
        while i < 4 {
            if self.neighbors[i] != pair.0 && self.neighbors[i] != pair.1 {
                res.0 = self.neighbors[i];
                i += 1;
                break;
            }
            i += 1;
        }
        while i < 4 {
            if self.neighbors[i] != pair.0 && self.neighbors[i] != pair.1 {
                res.1 = self.neighbors[i];
                break;
            }
            i += 1;
        }
        res
    }
}

fn run(input: &str) -> u16 {
    let mut parser = Parser::from_input(&input);
    let mut nodes = vec![
        Node {
            neighbors: [u16::MAX; 4]
        };
        2048
    ];
    // parse
    while !parser.eof() {
        let src = parser
            .parse_usize()
            .expect(&format!("unexpected input at {}", parser.cur));
        assert_eq!(parser.peek(), Some(&b'-'));
        parser.cur += 1;
        loop {
            let dst = parser.parse_usize().expect("unexpected input");
            nodes[src].link(dst);
            nodes[dst].link(src);
            if parser.peek() != Some(&b',') {
                parser.skip_whitespace();
                break;
            } else {
                parser.cur += 1;
            }
        }
    }

    let corner = nodes
        .iter()
        .enumerate()
        .find(|(_i, n)| n.is_corner())
        .expect("could not find corner!");

    let mut tridiag = (corner.1.neighbors[0], corner.1.neighbors[1]);
    let mut diag = vec![corner.0 as u16];
    // iterate over diagonal
    loop {
        let new_diag = nodes[tridiag.0 as usize]
            .diag_intersect(nodes[tridiag.1 as usize], *diag.last().unwrap());
        if nodes[new_diag as usize].is_corner() {
            return diag[diag.len() / 2];
        }
        diag.push(new_diag);
        tridiag = nodes[new_diag as usize].tridiag_except(tridiag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"),
            6
        )
    }
}
