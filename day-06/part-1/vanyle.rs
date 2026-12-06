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

    let target = (edge_size / 2, edge_size / 2);

    let mut current_row = first_row;
    for _ in 1..(edge_size) {
        let mut next_row = Vec::new();
        for el in &current_row {
            let current = graph[el].0.borrow();
            let current_pos = current.pos;
            for neighbor in &current.neighbors {
                if graph[neighbor].0.borrow().pos.0 == u32::MAX {
                    {
                        // println!("Row = {}", i);
                        graph[neighbor].0.borrow_mut().pos = (current_pos.0, current_pos.1 + 1);
                        if graph[neighbor].0.borrow_mut().pos == target {
                            return *neighbor as isize;
                        }
                    }
                    next_row.push(*neighbor);
                }
            }
        }
        current_row = next_row;
    }

    // we know we are looking for the node at (edge_size/2, edge_size/2)

    unreachable!()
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
