use std::collections::{HashSet, VecDeque};
use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

const MAZE_WALL: u8 = 0;
const MAZE_PATH: u8 = 1;

// we use the (x,y) convention
fn is_valid(maze: &[Vec<u8>], place: (isize, isize)) -> bool {
    place.0 >= 0
        && place.1 >= 0
        && place.1 < maze.len() as isize
        && place.0 < maze[0].len() as isize
        && maze[place.1 as usize][place.0 as usize] == MAZE_PATH
}

const MOVES: &[(isize, isize)] = &[(0, 1), (0, -1), (1, 0), (-1, 0)];

fn run(input: &str) -> isize {
    let mut result = 1;
    for maze_data in input.split("\n\n") {
        let mut maze: Vec<Vec<u8>> = Vec::new();
        let mut robots: Vec<(isize, isize)> = Vec::new();
        let mut goals: Vec<(isize, isize)> = Vec::new(); // There are new goals per region, so a vec is better here.
        let mut instruction_counter = 0;

        for (y, line) in maze_data.split("\n").enumerate() {
            let mut maze_row = Vec::new();
            for (x, c) in line.as_bytes().iter().enumerate() {
                match *c {
                    b'#' => maze_row.push(MAZE_WALL),
                    b'.' => maze_row.push(MAZE_PATH),
                    b'S' => {
                        goals.push((x as isize, y as isize));
                        maze_row.push(MAZE_PATH)
                    }
                    b'@' => {
                        robots.push((x as isize, y as isize));
                        maze_row.push(MAZE_PATH);
                    }
                    _ => {}
                }
            }
            maze.push(maze_row);
        }
        for r in robots {
            // We use a BFS to find the closest (and only) goal.
            // We know that each robot can only reach one wall (in the input)
            let mut queue = VecDeque::from([(r, 0)]);
            let mut explored: HashSet<(isize, isize)> = HashSet::new();
            while let Some((place, distance)) = queue.pop_front() {
                // Robots move up, down, right, or left.
                for robot_move in MOVES {
                    let new_place = (place.0 + robot_move.0, place.1 + robot_move.1);
                    if !is_valid(&maze, new_place) || explored.contains(&new_place) {
                        continue;
                    }
                    if goals.contains(&new_place) {
                        instruction_counter += distance + 1;
                        break;
                    }
                    explored.insert(new_place);
                    queue.push_back((new_place, distance + 1));
                }
            }
        }

        result *= instruction_counter;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################"),
            28
        );

        assert_eq!(
            run("#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"),
            48
        )
    }
}
