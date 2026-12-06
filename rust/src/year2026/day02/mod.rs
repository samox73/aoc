extern crate test;

use nom::{character::complete::one_of, combinator::map, multi::many1, IResult};

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 2);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 2);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

const TOKENS: &str = "roygbv";
const LENGTH: u64 = TOKENS.len() as u64;

fn parse(input: &str) -> IResult<&str, Vec<u64>> {
    many1(map(one_of(TOKENS), |c| {
        TOKENS
            .find(c)
            .map(|i| (i as u64 + LENGTH - 1) % LENGTH + 1)
            .unwrap()
    }))(input)
}

fn solve_a(input: &str) -> u64 {
    let mut solution = 0;
    let Ok((_, numbers)) = parse(input) else {
        panic!("could not parse '{input}'")
    };
    let mut current = 0;
    for next in numbers {
        let value = distance(current, next);
        current = next;
        solution += value
    }
    solution
}

fn distance(current: u64, next: u64) -> u64 {
    (next + LENGTH - current - 1) % LENGTH + 1
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let mut solution = 0;
    let Ok((_, mut numbers)) = parse(input) else {
        panic!("could not parse '{input}'")
    };
    numbers.sort();
    numbers.reverse();
    let mut current = 0;
    for next in numbers {
        let value = distance(current, next);
        current = next;
        solution += value
    }
    solution
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_a() {
        assert_eq!(solve_a("roygbv"), 11);
        assert_eq!(solve_a("vbgyor"), 30);
        assert_eq!(solve_a("vvvvvv"), 35);
    }

    #[test]
    fn examples_b() {
        assert_eq!(solve_b("rybryb"), 32);
        assert_eq!(solve_b("vrvbvg"), 33);
        assert_eq!(solve_b("groovyyoyo"), 55);
        assert_eq!(solve_b("roygbvroygbvroygbv"), 103);
    }
}
