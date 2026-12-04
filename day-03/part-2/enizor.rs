use std::env::args;
use std::time::Instant;

use aoc::enizor::grid::{Position, StrGrid};
use std::thread;
fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn run_para(offset: usize, nb_threads: usize, grid: &StrGrid) -> u32 {
    let mut cur = offset;
    let mut res = 0;
    while cur < grid.data.len() {
        let corner = grid.from_cur(cur);
        if grid.valid_pos(corner) && grid[corner] == b'#' {
            for dy in 0..(corner.x + 1).min(grid.grid_utils.length - corner.y) {
                for dx in 1..(grid.grid_utils.width - 1 - corner.x)
                    .min(grid.grid_utils.length - corner.y)
                    .min(grid.grid_utils.length - dy - corner.y)
                {
                    // Conditions for validity of those corners:
                    // 1. corner.x + dx < grid.grid_utils.width-1      ; valid by dx iterator
                    // 2. corner.y + dy < grid.grid_utils.length       ; valid by dy iterator
                    // 3. corner.x - dy >= 0                           ; valid by dy iterator
                    // 4. corner.y + dx < grid.grid_utils.length       ; valid by dx iterator
                    // 5. corner.x + dx - dy >= 0                      ; always valid since dx > 0 & 3.
                    // 6. corner.x + dx - dy < grid.grid_utils.width-1 ; always valid since dy >= 0 & 1.
                    // 7. corner.y + dy + dx < grid.grid_utils.length  ; valid by dy iterator
                    let corner2 = Position {
                        x: corner.x + dx,
                        y: corner.y + dy,
                    };
                    let corner3 = Position {
                        x: corner.x - dy,
                        y: corner.y + dx,
                    };
                    let corner4 = Position {
                        x: corner.x + dx - dy,
                        y: corner.y + dy + dx,
                    };
                    if grid[corner2] == b'#' && grid[corner3] == b'#' && grid[corner4] == b'#' {
                        res += 1;
                    }
                }
            }
        }
        cur += nb_threads;
    }
    res
}

fn run(input: &str) -> u32 {
    let grid = StrGrid::from_input(input);
    let mut res = 0;
    let nb_threads = thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1);

    thread::scope(|s| {
        let mut threads = Vec::with_capacity(nb_threads);
        for t in 0..nb_threads {
            let grid_ref = &grid;
            let t2 = t;
            threads.push(s.spawn(move || run_para(t2, nb_threads, grid_ref)));
        }
        for t in threads {
            res += t.join().unwrap();
        }
    });
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("....#..
.......
#......
.......
......#
.......
..#...."),
            1
        );
        assert_eq!(
            run("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"),
            6
        );
        assert_eq!(
            run("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"),
            6
        );
        assert_eq!(
            run("#.###
.##.#
##.##
.#.#.
.##.#
"),
            5
        );
        assert_eq!(
            run("#######
#######
#######
#######
#######
#######
#######"),
            196
        );
    }
}
