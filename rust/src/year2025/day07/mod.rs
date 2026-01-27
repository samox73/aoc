extern crate test;

use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::Write,
};

use itertools::Itertools;
use nom::{
    bytes::complete::tag, character::complete::u64, multi::separated_list0,
    sequence::separated_pair, IResult,
};
use petgraph::{
    dot::{Config, Dot},
    graph::{DiGraph, NodeIndex},
    visit::Topo,
};

use crate::utils::vec2::Vec2;

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 07);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 07);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn solve_a(input: &str) -> u64 {
    let mut solution = 0;
    let (start, splitters) = input.split_once("\n").unwrap();
    let mut beams = HashSet::new();
    let start_idx = start.find('S').unwrap();
    beams.insert(start_idx);
    for splitter in splitters.lines() {
        let mut chars = splitter.chars().collect_vec();
        let mut new_beams = beams.clone();
        for beam in beams {
            if splitter.as_bytes()[beam] == b'^' {
                new_beams.remove(&beam);
                solution += 1;
                new_beams.insert(beam - 1);
                new_beams.insert(beam + 1);
                chars[beam - 1] = '|';
                chars[beam + 1] = '|';
            } else {
                chars[beam] = '|';
            }
        }
        beams = new_beams;
    }
    solution
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let mut solution = 0;
    let graph = construct_graph(input);
    let dot = format!("{:?}", Dot::with_config(&graph, &[Config::EdgeNoLabel]));
    File::create("graph.dot")
        .unwrap()
        .write_all(dot.as_bytes())
        .unwrap();

    count_paths_to_leaves(&graph).values().sum()
}

fn count_paths_to_leaves(graph: &DiGraph<Vec2<u64>, ()>) -> HashMap<NodeIndex, u64> {
    let mut path_counts: HashMap<NodeIndex, u64> = HashMap::new();

    // Find the root (node with no incoming edges)
    let root = graph
        .node_indices()
        .find(|&n| {
            graph
                .neighbors_directed(n, petgraph::Direction::Incoming)
                .count()
                == 0
        })
        .unwrap();

    path_counts.insert(root, 1);

    // Traverse in topological order
    let mut topo = Topo::new(&graph);
    while let Some(node) = topo.next(&graph) {
        let count = *path_counts.get(&node).unwrap_or(&0);

        // Propagate count to all children
        for child in graph.neighbors(node) {
            *path_counts.entry(child).or_insert(0) += count;
        }
    }

    // Filter to only leaf nodes (no outgoing edges)
    path_counts
        .into_iter()
        .filter(|(node, _)| graph.neighbors(*node).count() == 0)
        .collect()
}

fn construct_graph(input: &str) -> DiGraph<Vec2<u64>, ()> {
    let mut graph = DiGraph::new();
    let mut node_indices: HashMap<Vec2<u64>, NodeIndex> = HashMap::new();

    let mut get_node = |graph: &mut DiGraph<_, _>, pos: Vec2<u64>| -> NodeIndex {
        *node_indices
            .entry(pos)
            .or_insert_with(|| graph.add_node(pos))
    };

    let (start_line, splitters) = input.split_once("\n").unwrap();
    let start_col = start_line.find('S').unwrap() as u64;

    // Track beams as (column, row) - row increases as we go down
    let mut beams: HashSet<u64> = HashSet::new();
    beams.insert(start_col);

    for (row, line) in splitters.lines().filter(|l| l.contains('^')).enumerate() {
        let current_row = (row + 1) as u64;
        let mut new_beams: HashSet<u64> = HashSet::new();
        // let mut new_beams = beams.clone();

        for &col in &beams {
            let parent_pos = Vec2::new(col, row as u64);
            let parent_node = get_node(&mut graph, parent_pos);

            if line.as_bytes()[col as usize] == b'^' {
                // Splitter: horizontal edges left and right
                let left_pos = Vec2::new(col - 1, current_row);
                let right_pos = Vec2::new(col + 1, current_row);
                let left_node = get_node(&mut graph, left_pos);
                let right_node = get_node(&mut graph, right_pos);
                graph.add_edge(parent_node, left_node, ());
                graph.add_edge(parent_node, right_node, ());
                new_beams.insert(col - 1);
                new_beams.insert(col + 1);
            } else {
                // Straight down: vertical edge
                let current_pos = Vec2::new(col, current_row);
                let current_node = get_node(&mut graph, current_pos);
                graph.add_edge(parent_node, current_node, ());
                new_beams.insert(col);
            }
        }
        beams = new_beams;
    }

    graph
}
