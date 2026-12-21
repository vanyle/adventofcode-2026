use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Debug)]
struct WorkshopTemplate<'a> {
    name: u8,
    rdist: Vec<[usize; 4 * 4]>, // FROM + TO * 4 (4x4 symetric matrix), by recursive level.
    map: Vec<&'a [u8]>,
    rmap: Vec<&'a [u8]>,
}

const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;

const AIR: u8 = b'.';
const MAX_ROOM_SIZE: usize = 19;
const ENTRY_POS: [(usize, usize); 4] = [(1, 0), (2, 1), (1, 2), (0, 1)]; // (x,y)

fn bfs(map: &[&[u8]], starting_point: (usize, usize), destination: (usize, usize)) -> usize {
    let mut queue = VecDeque::from([(starting_point, 0)]);
    let mut seen = HashSet::from([starting_point]);
    while let Some(((x, y), distance)) = queue.pop_front() {
        if (x, y) == destination {
            return distance;
        }
        for dir in TOP..=LEFT {
            let (ax, ay) = step((x, y), dir);
            if map.get(ay).and_then(|row| row.get(ax)) == Some(&AIR) && seen.insert((ax, ay)) {
                queue.push_back(((ax, ay), distance + 1));
            }
        }
    }
    usize::MAX
}

fn step((x, y): (usize, usize), dir: usize) -> (usize, usize) {
    match dir {
        TOP => (x, y.wrapping_sub(1)),
        RIGHT => (x + 1, y),
        BOTTOM => (x, y + 1),
        _ => (x.wrapping_sub(1), y),
    }
}

fn spacial_astar(
    template_name: u8,
    rooms: &[WorkshopTemplate],
    by_name: [usize; 256],
) -> [usize; 4 * 4] {
    const EXIT: usize = 4;
    let target = by_name[template_name as usize];
    let current: &WorkshopTemplate<'_> = &rooms[target];

    let level = current.rdist.len() - 1;
    let n = current.rmap.len();
    let cost = |(x, y): (usize, usize), from: usize, to: usize| {
        rooms[by_name[current.rmap[y][x] as usize]].rdist[level][from * 4 + to]
    };
    let dist_to_side = |(x, y): (usize, usize), side: usize| match side {
        TOP => y,
        RIGHT => n - 1 - x,
        BOTTOM => n - 1 - y,
        _ => x,
    };
    let side_cells = |side: usize| {
        (0..n).map(move |i| match side {
            TOP => (i, 0),
            RIGHT => (n - 1, i),
            BOTTOM => (i, n - 1),
            _ => (0, i),
        })
    };

    let mut dmap = [0; 4 * 4];
    for d1 in TOP..=LEFT {
        for d2 in d1 + 1..=LEFT {
            let mut heap: BinaryHeap<_> = side_cells(d1)
                .map(|pos| Reverse((dist_to_side(pos, d2), 0, pos, d1)))
                .collect();
            let mut closed = [false; MAX_ROOM_SIZE * MAX_ROOM_SIZE * 4];
            let mut distance = usize::MAX;
            while let Some(Reverse((_, g, pos, side))) = heap.pop() {
                if side == EXIT {
                    distance = g;
                    break;
                }
                let state = (pos.1 * MAX_ROOM_SIZE + pos.0) * 4 + side;
                if closed[state] {
                    continue;
                }
                closed[state] = true;
                if dist_to_side(pos, d2) == 0 {
                    let c = cost(pos, side, d2);
                    if c != usize::MAX {
                        heap.push(Reverse((g + c, g + c, pos, EXIT)));
                    }
                }
                for out in TOP..=LEFT {
                    let c = cost(pos, side, out);
                    let next = step(pos, out);

                    if out != side && c != usize::MAX && next.0 < n && next.1 < n {
                        let ng = g + c + 1;
                        heap.push(Reverse((
                            ng + dist_to_side(next, d2),
                            ng,
                            next,
                            (out + 2) % 4,
                        )));
                    }
                }
            }
            dmap[d1 * 4 + d2] = distance;
            dmap[d2 * 4 + d1] = distance;
        }
    }
    dmap
}

fn run_helper(input: &str, entry_pos_scale: usize) -> isize {
    let mut rooms: Vec<WorkshopTemplate> = Vec::new();
    let mut by_name: [usize; 256] = [0; 256];

    for room in input.split("\n\n\n") {
        let mut sections = room.trim().split("\n\n");
        let header = sections.next().unwrap();
        let name = header.as_bytes()["Room \"".len()];
        let rmap = sections
            .next()
            .unwrap()
            .lines()
            .map(str::as_bytes)
            .collect();
        let map = sections
            .next()
            .unwrap()
            .lines()
            .map(str::as_bytes)
            .collect();
        rooms.push(WorkshopTemplate {
            name,
            rdist: Vec::new(),
            map,
            rmap,
        });
    }

    for (i, r) in rooms.iter().enumerate() {
        by_name[r.name as usize] = i;
    }

    for r in &mut rooms {
        let mut dmap: [usize; 4 * 4] = [0; 4 * 4];
        for d1 in TOP..=LEFT {
            for d2 in TOP..=LEFT {
                if d1 == d2 {
                    continue;
                }
                if dmap[d2 * 4 + d1] != 0 {
                    dmap[d1 * 4 + d2] = dmap[d2 * 4 + d1]
                }
                let p1 = (
                    ENTRY_POS[d1].0 * entry_pos_scale,
                    ENTRY_POS[d1].1 * entry_pos_scale,
                );
                let p2 = (
                    ENTRY_POS[d2].0 * entry_pos_scale,
                    ENTRY_POS[d2].1 * entry_pos_scale,
                );
                dmap[d1 * 4 + d2] = bfs(&r.map, p1, p2);
            }
        }
        r.rdist.push(dmap);
    }

    let names = rooms.iter().map(|room| room.name).collect::<Vec<_>>();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let chunk_size = names.len().div_ceil(threads);
    for _ in 0..=8 {
        // 8 recursive expansions
        let new_dists: Vec<[usize; 4 * 4]> = std::thread::scope(|s| {
            let handles: Vec<_> = names
                .chunks(chunk_size)
                .map(|chunk| {
                    let rooms = &rooms;
                    s.spawn(move || {
                        chunk
                            .iter()
                            .map(|&name| spacial_astar(name, rooms, by_name))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap())
                .collect()
        });
        for (room, dmap) in rooms.iter_mut().zip(new_dists) {
            room.rdist.push(dmap);
        }
    }

    let rdist = &rooms[by_name[b'T' as usize]].rdist;
    rdist[rdist.len() - 1][LEFT * 4 + RIGHT] as isize
}

fn run(input: &str) -> isize {
    run_helper(input, 9)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run_helper(
                r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#,
                2
            ),
            19472200
        )
    }
}
