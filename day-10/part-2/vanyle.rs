use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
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
fn is_valid(maze: &Vec<Vec<u8>>, place: (isize, isize)) -> bool {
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

        let instruction_counter = solve(&maze, &robots, &goals);
        result *= instruction_counter;
    }
    result
}

struct Robot {
    next: Vec<[usize; 4]>,
    on_goal: Vec<bool>,
}

fn robot(maze: &Vec<Vec<u8>>, start: (isize, isize), goals: &[(isize, isize)]) -> Robot {
    let mut cells = vec![start];
    let mut index = HashMap::from([(start, 0)]);
    let mut i = 0;
    while i < cells.len() {
        for m in MOVES {
            let n = (cells[i].0 + m.0, cells[i].1 + m.1);
            if is_valid(maze, n) && !index.contains_key(&n) {
                index.insert(n, cells.len());
                cells.push(n);
            }
        }
        i += 1;
    }
    Robot {
        next: cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                std::array::from_fn(|d| {
                    *index
                        .get(&(c.0 + MOVES[d].0, c.1 + MOVES[d].1))
                        .unwrap_or(&i)
                })
            })
            .collect(),
        on_goal: cells.iter().map(|c| goals.contains(c)).collect(),
    }
}

fn solve(maze: &Vec<Vec<u8>>, robots: &[(isize, isize)], goals: &[(isize, isize)]) -> isize {
    let autos: Vec<Robot> = robots.iter().map(|&r| robot(maze, r, goals)).collect();
    let n = autos.len();
    let mut pairs = Vec::new();
    for i in 0..n {
        for j in if n == 1 { i } else { i + 1 }..n {
            pairs.push((i, j, pair_dist(&autos[i], &autos[j])));
        }
    }
    let h = |s: &[usize]| {
        pairs
            .iter()
            .map(|(i, j, t)| t[s[*i] * autos[*j].next.len() + s[*j]])
            .max()
            .unwrap() as usize
    };

    let start = vec![0; n];
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::from([Reverse((h(&start), 0, start))]);
    while let Some(Reverse((_, g, state))) = heap.pop() {
        if best[&state] < g {
            continue;
        }
        if h(&state) == 0 {
            return g as isize;
        }
        for d in 0..4 {
            let ns: Vec<usize> = state
                .iter()
                .zip(&autos)
                .map(|(&p, a)| a.next[p][d])
                .collect();
            let hv = h(&ns);
            if best.get(&ns).is_some_and(|&b| b <= g + 1) {
                continue;
            }
            best.insert(ns.clone(), g + 1);
            heap.push(Reverse((g + 1 + hv, g + 1, ns)));
        }
    }
    unreachable!();
}

fn pair_dist(a: &Robot, b: &Robot) -> Vec<u16> {
    let rev = |r: &Robot| {
        let mut p = vec![vec![Vec::new(); r.next.len()]; 4];
        for (x, nx) in r.next.iter().enumerate() {
            for d in 0..4 {
                p[d][nx[d]].push(x);
            }
        }
        p
    };
    let (ra, rb, nb) = (rev(a), rev(b), b.next.len());
    let mut dist = vec![u16::MAX; a.next.len() * nb];
    let mut queue = VecDeque::new();
    for x in 0..a.next.len() {
        for y in 0..nb {
            if a.on_goal[x] && b.on_goal[y] {
                dist[x * nb + y] = 0;
                queue.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        let nd = dist[x * nb + y] + 1;
        for d in 0..4 {
            for &px in &ra[d][x] {
                for &py in &rb[d][y] {
                    if dist[px * nb + py] == u16::MAX {
                        dist[px * nb + py] = nd;
                        queue.push_back((px, py));
                    }
                }
            }
        }
    }
    dist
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
            21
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
            34
        )
    }
}
