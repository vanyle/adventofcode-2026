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
    let bytes = input.as_bytes();
    let side_length: i32 = bytes.iter().position(|b| *b == b'\n').unwrap() as i32 + 1;

    let mut x = 0;
    let mut y = 0;
    let mut tree_positions: Vec<(i32, i32)> = Vec::new();
    for b in bytes.iter() {
        if *b == b'#' {
            tree_positions.push((x, y));
        }
        x += 1;
        if x >= side_length {
            x = 0;
            y += 1;
        }
    }

    let mut squares_found = 0;

    // 2996

    // FYI: The overwhelming amount of the runtime is spent in these 2 for-loops.
    for tree1 in &tree_positions {
        // To make a square (of some rotation), we need to pick 2 points and see of the 2 other exist.
        // We only consider the square with the 2 other point on the right side of the tree --> tree2 line.
        for tree2 in &tree_positions {
            // Enforce an order.
            if tree1.0 <= tree2.0 && (tree1.1 < tree2.1 || tree1.0 != tree2.0) {
                // tree1 --> tree2 vector multiplied by i.
                let rot_delta = (tree1.1 - tree2.1, tree2.0 - tree1.0);
                let p1 = (tree1.0 + rot_delta.0, tree1.1 + rot_delta.1);
                let p2 = (tree2.0 + rot_delta.0, tree2.1 + rot_delta.1);
                let i1 = p1.0 + p1.1 * side_length;
                let i2 = p2.0 + p2.1 * side_length;

                if i1 >= 0
                    && i2 >= 0
                    && i1 < bytes.len() as i32
                    && i2 < bytes.len() as i32
                    && bytes[i1 as usize] == b'#'
                    && bytes[i2 as usize] == b'#'
                {
                    squares_found += 1;
                }
            }
        }
    }

    squares_found / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("#.###
.##.#
##.##
.#.#.
.##.#"),
            5
        );

        assert_eq!(
            run("#.#.#
.....
#.#.#
.....
#.#.#"),
            6
        );
    }
}
