use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

const RIGHT: u8 = 1;
const LEFT: u8 = 2;
const DOWN: u8 = 4;
const UP: u8 = 8;
const PIPEH: u8 = LEFT | RIGHT;
const PIPEV: u8 = UP | DOWN;
const PIPEL: u8 = UP | RIGHT;
const PIPEF: u8 = DOWN | RIGHT;
const PIPEJ: u8 = UP | LEFT;
const PIPE7: u8 = DOWN | LEFT;

#[derive(Clone)]
struct State {
    on: Vec<u8>,
    off: Vec<u8>,
    end: Vec<usize>, // other end of the chain, valid for endpoints only
    edges: usize,
    queue: Vec<usize>,
}

struct Grid {
    blocked: Vec<bool>,
    deltas: [usize; 4],
    n: usize,
}

impl Grid {
    fn on(&self, state: &mut State, i: usize, d: usize) -> bool {
        let j = i.wrapping_add(self.deltas[d]);
        if state.on[i] >> d & 1 == 1 {
            return true;
        }
        if state.off[i] >> d & 1 == 1
            || state.on[i].count_ones() == 2
            || state.on[j].count_ones() == 2
        {
            return false;
        }
        let (ea, eb) = (state.end[i], state.end[j]);
        if ea == j {
            if state.edges + 1 != self.n {
                return false;
            }
        } else {
            state.end[ea] = eb;
            state.end[eb] = ea;
        }
        state.on[i] |= 1 << d;
        state.on[j] |= 1 << (d ^ 1);
        state.edges += 1;
        state.queue.extend([i, j]);
        // Don't close early
        if ea != j && state.edges + 1 != self.n {
            for d2 in 0..4 {
                if ea.wrapping_add(self.deltas[d2]) == eb && state.on[ea] >> d2 & 1 == 0 {
                    self.off(state, ea, d2);
                }
            }
        }
        true
    }

    fn off(&self, state: &mut State, i: usize, d: usize) -> bool {
        let j = i.wrapping_add(self.deltas[d]);
        if state.off[i] >> d & 1 == 1 {
            return true;
        }
        if state.on[i] >> d & 1 == 1 {
            return false;
        }
        state.off[i] |= 1 << d;
        state.off[j] |= 1 << (d ^ 1);
        state.queue.extend([i, j]);
        true
    }

    fn propagate(&self, state: &mut State) -> bool {
        while let Some(i) = state.queue.pop() {
            if self.blocked[i] {
                continue;
            }
            let (a, b) = (state.on[i].count_ones(), state.off[i].count_ones());
            if b > 2 {
                return false;
            }
            for d in 0..4 {
                if (state.on[i] | state.off[i]) >> d & 1 == 0 {
                    let ok = if a == 2 {
                        self.off(state, i, d)
                    } else if b == 2 {
                        self.on(state, i, d)
                    } else {
                        true
                    };
                    if !ok {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn solve(&self, mut state: State) -> Option<State> {
        if !self.propagate(&mut state) {
            return None;
        }
        if state.edges == self.n {
            return Some(state);
        }
        // Branch on an unknown edge of the most constraned cell.
        let (_, i) = (0..state.on.len())
            .filter(|&i| !self.blocked[i] && (state.on[i] | state.off[i]) != 15)
            .map(|i| {
                (
                    (state.on[i] == 0) as u32 * 8 + 4 - (state.on[i] | state.off[i]).count_ones(),
                    i,
                )
            })
            .min()?;
        let d = (0..4).find(|d| (state.on[i] | state.off[i]) >> d & 1 == 0)?;
        let mut branch = state.clone();
        if self.on(&mut branch, i, d)
            && let Some(r) = self.solve(branch)
        {
            return Some(r);
        }
        self.off(&mut state, i, d);
        self.solve(state)
    }
}

fn run(input: &str) -> isize {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let (h, w) = (rows.len(), rows[0].len());
    let w2 = w + 2;
    let at = |i: usize| -> u8 {
        let (x, y) = (i % w2, i / w2);
        if x == 0 || y == 0 || x > w || y > h {
            b'#'
        } else {
            rows[y - 1][x - 1]
        }
    };
    let sz = w2 * (h + 2);
    let blocked: Vec<bool> = (0..sz).map(|i| at(i) == b'#').collect();
    let grid = Grid {
        n: blocked.iter().filter(|&&b| !b).count(),
        deltas: [1, usize::MAX, w2, w2.wrapping_neg()],
        blocked,
    };
    let mut state = State {
        on: vec![0; sz],
        off: vec![0; sz],
        end: (0..sz).collect(),
        edges: 0,
        queue: (0..sz).collect(),
    };
    for i in 0..sz {
        if grid.blocked[i] {
            continue;
        }
        for d in 0..4 {
            if grid.blocked[i.wrapping_add(grid.deltas[d])] {
                state.off[i] |= 1 << d;
            }
        }
        let m = match at(i) {
            b'-' => PIPEH,
            b'|' => PIPEV,
            b'L' => PIPEL,
            b'F' => PIPEF,
            b'J' => PIPEJ,
            b'7' => PIPE7,
            _ => 0,
        };
        for d in 0..4 {
            if m >> d & 1 == 1 {
                grid.on(&mut state, i, d);
            }
        }
    }
    let state = grid.solve(state).unwrap();
    let cost = |m: u8| match m {
        PIPEV => 2,
        PIPEH => 3,
        PIPEF => 5,
        PIPE7 => 7,
        PIPEL => 11,
        PIPEJ => 13,
        _ => 0,
    };
    (0..sz)
        .filter(|&i| !grid.blocked[i])
        .map(|i| cost(state.on[i]) * ((i / w2 - 1) + (i % w2 - 1) * 1000 + 1) as isize)
        .sum()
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
