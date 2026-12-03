use std::env::args;
use std::time::Instant;

use aoc::enizor::grid::{Position, StrGrid};

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn run(input: &str) -> usize {
    let grid = StrGrid::from_input(input);
    let mut res = 0;
    for x in 0..grid.grid_utils.width {
        for y in 0..grid.grid_utils.length {
            let pos = Position { x, y };
            if grid.valid_pos(pos) && grid[pos] == b'#' {
                let mut corner = pos;
                while grid.step_mut(&mut corner, aoc::enizor::grid::Direction::Right) {
                    if grid[corner] == b'#' {
                        let size = corner.x - pos.x;
                        let corner2 = Position {
                            x: corner.x,
                            y: corner.y + size,
                        };
                        if grid.valid_pos(corner2) && grid[corner2] == b'#' {
                            let corner3 = Position {
                                x: pos.x,
                                y: pos.y + size,
                            };
                            if grid.valid_pos(corner3) && grid[corner3] == b'#' {
                                res += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("#..#
.##.
.##.
#..#"),
            2
        );
        assert_eq!(
            run("#...#
.....
..#.#
.....
#.#.#"),
            2
        );
        assert_eq!(
            run("#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"),
            2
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
            run("#.#.#
.....
#.#.#
.....
#.#.#"),
            5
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
