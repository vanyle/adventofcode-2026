use std::env::args;
use std::time::Instant;

use aoc::enizor::grid::{ALL_DIRECTIONS, Direction::*, GridUtils, Position, StrGrid};

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

const CONNECT_LEFT: u8 = 1;
const CONNECT_UP: u8 = 2;
const CONNECT_RIGHT: u8 = 4;
const CONNECT_DOWN: u8 = 8;

const CONNECTORS: [u8; 17] = make_connectors();
const CONNECTORS_FROM_ASCII: [u8; 128] = make_connectors_ascii();

const fn make_connectors() -> [u8; 17] {
    let mut res = [b'%'; 17];
    res[0] = b'#';
    res[CONNECT_UP as usize | CONNECT_DOWN as usize] = b'|';
    res[CONNECT_LEFT as usize | CONNECT_RIGHT as usize] = b'-';
    res[CONNECT_RIGHT as usize | CONNECT_DOWN as usize] = b'F';
    res[CONNECT_LEFT as usize | CONNECT_DOWN as usize] = b'7';
    res[CONNECT_UP as usize | CONNECT_RIGHT as usize] = b'L';
    res[CONNECT_LEFT as usize | CONNECT_UP as usize] = b'J';
    res
}

const fn make_connectors_ascii() -> [u8; 128] {
    let mut res = [b'%'; 128];
    res[b'|' as usize] = CONNECT_UP | CONNECT_DOWN;
    res[b'-' as usize] = CONNECT_LEFT | CONNECT_RIGHT;
    res[b'F' as usize] = CONNECT_RIGHT | CONNECT_DOWN;
    res[b'7' as usize] = CONNECT_LEFT | CONNECT_DOWN;
    res[b'L' as usize] = CONNECT_UP | CONNECT_RIGHT;
    res[b'J' as usize] = CONNECT_LEFT | CONNECT_UP;
    res
}

fn points_from_char(c: u8) -> usize {
    match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}
fn pos_factor(pos: Position) -> usize {
    1 + pos.x * 1000 + pos.y
}

fn register_around(pos: Position, grid: &GridUtils, queue: &mut Vec<Position>, bytes: &[u8]) {
    for d in ALL_DIRECTIONS {
        if let Some(p2) = grid.step(pos, d)
            && p2.x < grid.width - 1
            && bytes[grid.cur(p2)] > 15
        {
            queue.push(p2);
        }
    }
}

fn run(input: &str) -> usize {
    let gridutils = StrGrid::from_input(&input).grid_utils;
    let mut bytes = input.as_bytes().to_owned();
    let mut queue = Vec::new();
    for x in [0, gridutils.width - 2] {
        for y in [0, gridutils.length - 1] {
            queue.push(Position { x, y });
        }
    }
    let mut res = 0;
    for (i, b) in input.as_bytes().iter().enumerate() {
        let p = points_from_char(*b);
        let pos = gridutils.from_cur(i);
        if p > 0 {
            res += p * pos_factor(pos);
            register_around(pos, &gridutils, &mut queue, &bytes);
            bytes[i] = CONNECTORS_FROM_ASCII[*b as usize];
        } else {
            match b {
                b'#' => {
                    bytes[i] = 0;
                    register_around(pos, &gridutils, &mut queue, &bytes);
                }
                b'\n' => bytes[i] = 0,
                _ => bytes[i] = 16,
            }
        }
    }
    while let Some(pos) = queue.pop() {
        let cur = gridutils.cur(pos);
        if bytes[cur] > 15 {
            let mut connected = 0;
            let mut disconnected = 0;
            if let Some(p2) = gridutils.step(pos, Up) {
                let c2 = gridutils.cur(p2);
                if bytes[c2] < 16 {
                    if bytes[c2] & CONNECT_DOWN > 0 {
                        connected |= CONNECT_UP;
                    } else {
                        disconnected |= CONNECT_UP;
                    }
                }
            } else {
                disconnected |= CONNECT_UP;
            }
            if let Some(p2) = gridutils.step(pos, Down) {
                let c2 = gridutils.cur(p2);
                if bytes[c2] < 16 {
                    if bytes[c2] & CONNECT_UP > 0 {
                        connected |= CONNECT_DOWN;
                    } else {
                        disconnected |= CONNECT_DOWN;
                    }
                }
            } else {
                disconnected |= CONNECT_DOWN;
            }
            if let Some(p2) = gridutils.step(pos, Left) {
                let c2 = gridutils.cur(p2);
                if bytes[c2] < 16 {
                    if bytes[c2] & CONNECT_RIGHT > 0 {
                        connected |= CONNECT_LEFT;
                    } else {
                        disconnected |= CONNECT_LEFT;
                    }
                }
            } else {
                disconnected |= CONNECT_LEFT;
            }
            if let Some(p2) = gridutils.step(pos, Right)
                && p2.x < gridutils.width - 1
            {
                let c2 = gridutils.cur(p2);
                if bytes[c2] < 16 {
                    if bytes[c2] & CONNECT_LEFT > 0 {
                        connected |= CONNECT_RIGHT;
                    } else {
                        disconnected |= CONNECT_RIGHT;
                    }
                }
            } else {
                disconnected |= CONNECT_RIGHT;
            }
            if connected.count_ones() == 2 {
                bytes[cur] = connected;
                let p = points_from_char(CONNECTORS[connected as usize]);
                res += p * pos_factor(pos);
                register_around(pos, &gridutils, &mut queue, &bytes);
            } else if disconnected.count_ones() == 2 {
                bytes[cur] = !disconnected & 0xF;
                let p = points_from_char(CONNECTORS[(!disconnected & 0xF) as usize]);
                res += p * pos_factor(pos);
                register_around(pos, &gridutils, &mut queue, &bytes);
            }
        }
    }
    res
}

#[allow(dead_code)]
fn debug_bytes(bytes: &[u8], grid: &GridUtils) {
    let mut clone = bytes.to_vec();
    for i in 0..bytes.len() {
        clone[i] = CONNECTORS[bytes[i] as usize];
    }
    for y in 0..grid.length - 1 {
        clone[grid.width - 1 + grid.width * y] = b'\n';
    }
    eprintln!("{}", String::from_utf8(clone).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("F-7
|#|
L-J"),
            50104
        );
        assert_eq!(
            run("...#..
......
F...F.
L..7..
......
...#.."),
            290521
        );
        assert_eq!(
            run("..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"),
            1853455
        );
    }
}
