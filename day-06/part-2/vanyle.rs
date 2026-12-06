use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

struct Node {
    neighbors: HashSet<u32>,
    pos: (u32, u32),
}

struct GraphEntry(RefCell<Node>);

impl GraphEntry {
    fn new(neighbors: HashSet<u32>) -> GraphEntry {
        GraphEntry(RefCell::new(Node {
            neighbors,
            pos: (u32::MAX, u32::MAX),
        }))
    }
}

impl std::fmt::Debug for GraphEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "({};{}| {})",
            self.0.borrow().pos.0,
            self.0.borrow().pos.1,
            self.0
                .borrow()
                .neighbors
                .iter()
                .map(|u| u.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

// Copy-pasted bullshit:

#[derive(Debug, Clone, Copy)]
struct Affine2D {
    a: f64,
    b: f64,
    tx: f64,
    c: f64,
    d: f64,
    ty: f64,
}

fn solve_3x3(mut m: [[f64; 3]; 3], mut rhs: [f64; 3]) -> Option<[f64; 3]> {
    for col in 0..3 {
        // Find pivot row with largest absolute value in current column
        let mut pivot_row = col;
        let mut max_val = m[col][col].abs();
        for row in (col + 1)..3 {
            let val = m[row][col].abs();
            if val > max_val {
                max_val = val;
                pivot_row = row;
            }
        }

        if max_val < 1e-12 {
            return None;
        }

        if pivot_row != col {
            m.swap(col, pivot_row);
            rhs.swap(col, pivot_row);
        }

        for row in (col + 1)..3 {
            let factor = m[row][col] / m[col][col];
            for k in col..3 {
                m[row][k] -= factor * m[col][k];
            }
            rhs[row] -= factor * rhs[col];
        }
    }

    // Back-substitution
    let mut x = [0.0; 3];
    for row in (0..3).rev() {
        let mut sum = rhs[row];
        for k in (row + 1)..3 {
            sum -= m[row][k] * x[k];
        }
        x[row] = sum / m[row][row];
    }

    Some(x)
}

impl Affine2D {
    fn from_three_pairs(src: [(f64, f64); 3], dst: [(f64, f64); 3]) -> Option<Self> {
        let m = [
            [src[0].0, src[0].1, 1.0],
            [src[1].0, src[1].1, 1.0],
            [src[2].0, src[2].1, 1.0],
        ];

        let rhs_x = [dst[0].0, dst[1].0, dst[2].0];
        let rhs_y = [dst[0].1, dst[1].1, dst[2].1];

        let sol_x = solve_3x3(m, rhs_x)?;
        let sol_y = solve_3x3(m, rhs_y)?;

        Some(Self {
            a: sol_x[0],
            b: sol_x[1],
            tx: sol_x[2],
            c: sol_y[0],
            d: sol_y[1],
            ty: sol_y[2],
        })
    }

    fn transform_point(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let x_out = self.a * x + self.b * y + self.tx;
        let y_out = self.c * x + self.d * y + self.ty;
        (x_out, y_out)
    }
}

fn run(input: &str) -> isize {
    let mut graph: HashMap<u32, GraphEntry> = HashMap::new();
    for line in input.split("\n") {
        let (from, to) = line.split_once("-").unwrap();
        let from = from.parse::<u32>().unwrap();
        let neighbors: HashSet<_> = to
            .split(",")
            .map(|nstr| nstr.parse::<u32>().unwrap())
            .collect();
        for neighbor in &neighbors {
            graph
                .entry(*neighbor)
                .or_insert(GraphEntry::new(HashSet::new()));
        }
        graph.entry(from).insert_entry(GraphEntry::new(neighbors));
    }

    // Bi-directionalize the graph.
    for (entry, children) in &graph {
        for c in children.0.borrow().neighbors.iter() {
            if let Some(val) = graph.get(c) {
                val.0.borrow_mut().neighbors.insert(*entry);
            };
        }
    }

    // corners = [137, 900, 611, 691]
    // println!(
    //     "corners = {:?}",
    //     (graph
    //         .iter()
    //         .filter(|(_, c)| c.0.borrow().neighbors.len() == 2)
    //         .map(|(e, _)| *e)
    //         .collect::<Vec<_>>())
    // );

    // Assign coordinates to a row, starting from a corner marked as the origin
    let origin = graph
        .iter()
        .filter(|(_, c)| c.0.borrow().neighbors.len() == 2)
        .map(|(e, _)| *e)
        .next()
        .unwrap();
    let edge_size = f32::sqrt(graph.len() as f32) as u32;
    {
        graph[&origin].0.borrow_mut().pos = (0, 0);
    }

    // println!("Origin = {}", origin);

    // Do a random edge.
    let mut dist_from_origin = 1;
    let mut point = {
        let point = graph[&origin].0.borrow_mut();
        *(point.neighbors.iter().next().unwrap())
    };
    let mut previous = origin;

    let mut first_row = vec![origin, point];
    {
        for _ in 0..(edge_size - 1) {
            // println!("Origin row = {}", point);
            let mut p = graph[&point].0.borrow_mut();
            p.pos = (dist_from_origin, 0);

            let Some(next_point) = p
                .neighbors
                .iter()
                .find(|n| **n != previous && graph[*n].0.borrow().neighbors.len() <= 3)
            else {
                unreachable!("Not found: {:?}", p.neighbors); // should never happend due to how the grid is structured.
            };
            dist_from_origin += 1;
            previous = point;
            point = *next_point;
            first_row.push(point);
        }
    }

    let mut current_row = first_row;
    for i in 1..(edge_size) {
        let mut next_row = Vec::new();
        for el in &current_row {
            let current = graph[el].0.borrow();
            let current_pos = current.pos;
            for neighbor in &current.neighbors {
                if graph[neighbor].0.borrow().pos.0 == u32::MAX {
                    {
                        // println!("Row = {}", i);
                        graph[neighbor].0.borrow_mut().pos = (current_pos.0, current_pos.1 + 1);
                    }
                    next_row.push(*neighbor);
                }
            }
        }
        current_row = next_row;
    }

    // At this point, all the points are properly annotated in our custom system.
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.

    let id_1_pos = graph[&1].0.borrow().pos;
    let id_2_pos = graph[&2].0.borrow().pos;
    let id_3_pos = graph[&3].0.borrow().pos;

    let id_4_pos = graph[&2026].0.borrow().pos;

    // We are looking for a linear transformation that maps these numbers
    let src = [
        (id_1_pos.0 as f64, id_1_pos.1 as f64),
        (id_2_pos.0 as f64, id_2_pos.1 as f64),
        (id_3_pos.0 as f64, id_3_pos.1 as f64),
    ];
    let dst = [(47.0, 30.0), (29.0, 59.0), (56.0, 35.0)];

    let transform = Affine2D::from_three_pairs(src, dst).unwrap();
    let p4_projected = transform.transform_point((id_4_pos.0 as f64, id_4_pos.1 as f64));

    let x = f64::round(p4_projected.0) as isize;
    let y = f64::round(p4_projected.1) as isize;

    // The solution is x.to_string() + "," + y.to_string()
    // Because we return an integer, I'm returning 1000*x + y
    // println!("The solution is: {},{}", x, y);
    x * 1000 + y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"),
            6
        )
    }
}
