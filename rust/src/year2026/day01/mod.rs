extern crate test;

use std::collections::HashMap;

use nom::{bytes::complete::tag, character::complete::u64, IResult};

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 1);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 1);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn parse(input: &str) -> IResult<&str, Vec<u64>> {
    nom::multi::separated_list1(tag("\n"), u64)(input)
}

fn count(parsed: Vec<u64>) -> Vec<(u64, i32)> {
    let mut counts = HashMap::new();
    for number in parsed {
        counts.entry(number).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|e| e.1);
    counts
}

fn solve_a(input: &str) -> u64 {
    let Ok((_, parsed)) = parse(input) else {
        panic!("could not parse '{input}'")
    };
    let mut counts = count(parsed);
    counts.reverse();
    counts[..3].iter().map(|e| e.0).product()
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let Ok((_, parsed)) = parse(input) else {
        panic!("could not parse '{input}'")
    };
    let counts = count(parsed);
    counts[..3].iter().map(|e| e.0).product()
}
