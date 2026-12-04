use std::env::args;
use std::thread;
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
    let side_length: i16 = bytes.iter().position(|b| *b == b'\n').unwrap() as i16;

    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut tree_positions = Vec::new();
    for b in bytes {
        if *b == b'#' {
            tree_positions.push((x, y));
        }
        if *b == b'#' || *b == b'.' {
            x += 1;
            if x >= side_length {
                x = 0;
                y += 1;
            }
        }
    }

    let deal_with_one_tree = |tree1: &(i16, i16)| -> isize {
        let mut squares_found = 0;
        // To make a square (of some rotation), we need to pick 2 points and see of the 2 other exist.
        // We only consider the square with the 2 other point on the right side of the tree --> tree2 line.
        for tree2 in &tree_positions {
            // tree1 --> tree2 vector multiplied by i.
            let rot_delta = (tree1.1 - tree2.1, tree2.0 - tree1.0);
            if rot_delta.0 < 0 || rot_delta.1 <= 0 {
                continue;
            }
            let p1 = (tree1.0 + rot_delta.0, tree1.1 + rot_delta.1);
            let p2 = (tree2.0 + rot_delta.0, tree2.1 + rot_delta.1);
            let i1 = p1.0 + p1.1 * (side_length + 1);
            let i2 = p2.0 + p2.1 * (side_length + 1);

            if p1.0 >= 0
                && p2.0 >= 0
                && p1.1 >= 0
                && p2.1 >= 0
                && p1.0 < side_length
                && p2.0 < side_length
                && p1.1 < side_length
                && p2.1 < side_length
                && bytes[i1 as usize] == b'#'
                && bytes[i2 as usize] == b'#'
            {
                squares_found += 1;
            }
        }
        squares_found
    };

    let n_threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(tree_positions.len().max(1));

    let chunk_size = tree_positions.len().div_ceil(n_threads);

    thread::scope(|s| {
        let mut handles = Vec::with_capacity(n_threads);

        for chunk in tree_positions.chunks(chunk_size) {
            let process_ref = &deal_with_one_tree;
            handles.push(s.spawn(move || {
                let mut local_sum = 0;
                for element in chunk {
                    local_sum += process_ref(element);
                }
                local_sum
            }));
        }

        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .sum::<isize>()
    })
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
            6
        );
    }
}
