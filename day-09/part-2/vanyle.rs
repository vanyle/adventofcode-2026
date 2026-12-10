use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

// Bitfield mask
const BLOCK: u8 = 1;
const PIPEV: u8 = 2;
const PIPEH: u8 = 4;
const PIPEL: u8 = 8;
const PIPEF: u8 = 16;
const PIPEJ: u8 = 32;
const PIPE7: u8 = 64;
const NEED_PRINT: u8 = 128;
const UNKNOWN: u8 = PIPE7 | PIPEF | PIPEJ | PIPEL | PIPEH | PIPEV | NEED_PRINT;
const PLACEABLE: u8 = PIPE7 | PIPEF | PIPEJ | PIPEL | PIPEH | PIPEV;

#[inline]
fn neighbors(pos: (i32, i32)) -> [(i32, i32); 4] {
    let (x, y) = pos;
    [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
}
fn debug_print(allowed: &[Vec<u8>]) {
    for row in allowed {
        let line: String = row
            .iter()
            .map(|&c| match c & (PLACEABLE | BLOCK) {
                BLOCK => '#',
                PIPEV => '|',
                PIPEH => '-',
                PIPEL => 'L',
                PIPEF => 'F',
                PIPEJ => 'J',
                PIPE7 => '7',
                0 => '!',
                p => char::from_digit(p.count_ones(), 10).unwrap(),
            })
            .collect();
        eprintln!("{}", line);
    }
    eprintln!();
}

fn run(input: &str) -> isize {
    let mut allowed: Vec<Vec<u8>> = Vec::with_capacity(141);
    for l in input.split("\n") {
        let mut row: Vec<u8> = Vec::with_capacity(141);
        for c in l.bytes() {
            match c {
                b'.' => row.push(UNKNOWN),
                b'#' => row.push(BLOCK),
                b'|' => row.push(PIPEV),
                b'-' => row.push(PIPEH),
                b'L' => row.push(PIPEL),
                b'F' => row.push(PIPEF),
                b'J' => row.push(PIPEJ),
                b'7' => row.push(PIPE7),
                _ => {}
            }
        }
        allowed.push(row);
    }

    let mut made_progress = true;
    while made_progress {
        made_progress = false;
        for y in 0..allowed.len() {
            for x in 0..allowed[y].len() {
                let c = allowed[y][x];
                if (c & PLACEABLE).count_ones() > 1 {
                    let mut new_c = c;
                    let neighbours = neighbors((x as i32, y as i32));
                    for n in neighbours {
                        let (towards_n, towards_c) = match (n.0 - x as i32, n.1 - y as i32) {
                            (1, 0) => (PIPEH | PIPEL | PIPEF, PIPEH | PIPEJ | PIPE7),
                            (-1, 0) => (PIPEH | PIPEJ | PIPE7, PIPEH | PIPEL | PIPEF),
                            (0, 1) => (PIPEV | PIPEF | PIPE7, PIPEV | PIPEL | PIPEJ),
                            (0, -1) => (PIPEV | PIPEL | PIPEJ, PIPEV | PIPEF | PIPE7),
                            _ => unreachable!("neighbors are orthogonal"),
                        };
                        if n.0 < 0
                            || n.0 >= allowed[y].len() as i32
                            || n.1 < 0
                            || n.1 >= allowed.len() as i32
                        {
                            // No pipe can point outside the map.
                            new_c &= !towards_n;
                            continue;
                        }
                        let c2 = allowed[n.1 as usize][n.0 as usize];
                        if (c2 & PLACEABLE).count_ones() > 1 {
                            continue; // We don't make this type of deduction in part 1.
                        }
                        match c2 & (PLACEABLE | BLOCK) {
                            PIPEV | PIPEH | PIPEL | PIPEF | PIPEJ | PIPE7 => {
                                if c2 & towards_c != 0 {
                                    new_c &= towards_n | NEED_PRINT;
                                } else {
                                    new_c &= !towards_n | NEED_PRINT;
                                }
                            }
                            BLOCK => {
                                new_c &= !towards_n;
                            }
                            _ => unreachable!("count_ones == 1 or 0, so this is not possible"),
                        }
                    }
                    if new_c != c {
                        allowed[y][x] = new_c;
                        made_progress = true;
                    }
                }
            }
        }
    }

    // debug_print(&allowed);

    let mut costs: [i16; 256] = [0; 256];
    costs[PIPEV as usize] = 2;
    costs[PIPEH as usize] = 3;
    costs[PIPEF as usize] = 5;
    costs[PIPE7 as usize] = 7;
    costs[PIPEL as usize] = 11;
    costs[PIPEJ as usize] = 13;

    let mut total_print_time = 0;
    for y in 0..allowed.len() {
        for x in 0..allowed[y].len() {
            let c = allowed[y][x];
            // ignore need print??
            // if (c & NEED_PRINT) == 0 {
            //     continue;
            // }
            let p = c & PLACEABLE;
            if p.count_ones() != 1 {
                continue;
            }

            let ccost = costs[(c & PLACEABLE) as usize] as isize;
            let total_cost = ccost * (y + (x * 1000) + 1) as isize;

            total_print_time += total_cost
        }
    }

    total_print_time
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("...
.#.
..."),
            50104
        )
    }

    #[test]
    fn run_test2() {
        assert_eq!(
            run("F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ"),
            662985
        )
    }

    #[test]
    fn run_test3() {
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
.........."),
            2663193
        )
    }
}
