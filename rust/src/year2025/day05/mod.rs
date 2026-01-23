extern crate test;

use nom::{
    bytes::complete::tag,
    character::complete::{newline, u64},
    multi::{many1, separated_list0},
    sequence::separated_pair,
    IResult,
};
use rangemap::RangeInclusiveSet;

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 05);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 05);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn parse(input: &str) -> IResult<&str, (Vec<(u64, u64)>, Vec<u64>)> {
    separated_pair(
        separated_list0(newline, separated_pair(u64, tag("-"), u64)),
        many1(newline),
        separated_list0(newline, u64),
    )(input)
}

fn solve_a(input: &str) -> u64 {
    let Ok((_, (raw_ranges, ids))) = parse(&input) else {
        panic!("could not parse '{input}'")
    };
    let mut ranges = RangeInclusiveSet::new();
    for r in raw_ranges {
        ranges.insert(r.0..=r.1);
    }
    ids.iter().filter(|id| ranges.contains(id)).count() as u64
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let Ok((_, (raw_ranges, _))) = parse(&input) else {
        panic!("could not parse '{input}'")
    };
    let mut ranges = RangeInclusiveSet::new();
    for r in raw_ranges {
        ranges.insert(r.0..=r.1);
    }
    ranges.iter().map(|r| r.clone().count()).sum::<usize>() as u64
}
