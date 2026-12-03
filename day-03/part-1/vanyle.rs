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

    for tree in tree_positions.iter() {
        // Potential squares are on the line.
        for potential_side_length in 1..(side_length - tree.0) {
            // We could probably store the trees on the line to avoid testing the whole line but ...
            let i1 = tree.0 + potential_side_length + tree.1 * side_length;
            if i1 < 0 || i1 >= bytes.len() as i32 || bytes[i1 as usize] != b'#' {
                continue;
            }

            let i2 =
                tree.0 + potential_side_length + (tree.1 + potential_side_length) * side_length;
            let i3 = tree.0 + (tree.1 + potential_side_length) * side_length;

            if i2 >= 0
                && i3 >= 0
                && i2 < bytes.len() as i32
                && i3 < bytes.len() as i32
                && bytes[i2 as usize] == b'#'
                && bytes[i3 as usize] == b'#'
            {
                squares_found += 1;
            }
        }
    }

    squares_found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("#.#.#
.....
#.#.#
.....
#.#.#"),
            5
        );

        assert_eq!(
            run(".##..
.##.#
.....
#.##.
..##."),
            2
        );

        assert_eq!(
            run("#####
#####
#####
#####
#####"),
            30
        );
    }
}
