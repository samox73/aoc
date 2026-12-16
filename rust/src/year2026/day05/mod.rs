use std::collections::{HashSet, VecDeque};

use itertools::Itertools;

extern crate test;

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 5);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 5);
    b.iter(|| solve_b(&input));
}

pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

#[derive(Debug)]
enum Op {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Oct,
    Bksp,
}

impl Op {
    fn parse(s: &str) -> Op {
        let s = s.trim_matches(['[', ']']);
        match s {
            "oct" => Op::Oct,
            "bksp" => Op::Bksp,
            _ if let Some(n) = s.strip_prefix('*') => Op::Multiply(n.parse().unwrap()),
            _ if let Some(n) = s.strip_prefix('/') => Op::Divide(n.parse().unwrap()),
            _ if let Some((a, b)) = s.split_once("->") => {
                Op::Replace(a.parse().unwrap(), b.parse().unwrap())
            }
            _ => Op::Append(s.parse().unwrap()),
        }
    }

    fn apply(&self, current: u64) -> u64 {
        match self {
            Op::Append(n) => current * 10 + n,
            Op::Multiply(n) => current * n,
            Op::Divide(n) => current / n,
            Op::Replace(a, b) => current
                .to_string()
                .replace(*a, &b.to_string())
                .parse()
                .unwrap(),
            Op::Oct => format!("{current:o}").parse::<u64>().unwrap(),
            Op::Bksp => current / 10,
        }
    }
}

fn solve_a(input: &str) -> u64 {
    let mut seen = HashSet::new();
    let ops = input.split_whitespace().map(Op::parse).collect_vec();
    for i in 0..ops.len() {
        seen.insert(ops[i].apply(0));
        for j in 0..ops.len() {
            seen.insert(ops[i].apply(ops[j].apply(0)));
            for k in 0..ops.len() {
                seen.insert(ops[i].apply(ops[j].apply(ops[k].apply(0))));
            }
        }
    }
    seen.iter().sum()
}

fn solve_b(input: &str) -> u64 {
    let mut seen = HashSet::new();
    let ops = input.split_whitespace().map(Op::parse).collect_vec();
    let mut stack: VecDeque<(u64, &Op)> = VecDeque::new();
    for op in &ops {
        stack.push_back((0, op));
    }
    while let Some((mut state, op)) = stack.pop_back() {
        state = op.apply(state);
        if seen.contains(&state) || state > 9999 {
            continue;
        }
        seen.insert(state);
        for op in &ops {
            stack.push_back((state, op));
        }
    }
    seen.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_a() {
        assert_eq!(solve_a(""), 0);
    }

    #[test]
    fn examples_b() {
        assert_eq!(solve_b(""), 0);
    }
}
