extern crate test;

use itertools::Itertools;
use nom::{
    character::complete::{newline, one_of},
    multi::many1,
    IResult,
};

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 4);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 4);
    b.iter(|| solve_b(&input));
}

pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn parse(input: &str) -> IResult<&str, Vec<Vec<char>>> {
    nom::multi::separated_list1(newline, many1(one_of("roygbv?")))(input)
}

fn code_length_valid(chars: &[char], code_length: usize) -> bool {
    let mut code: Vec<char> = vec!['?'; code_length];
    for j in 0..chars.len() {
        let lhs = code[j % code_length];
        let rhs = chars[j];
        if lhs != rhs {
            if lhs == '?' {
                code[j % code_length] = chars[j];
            } else if rhs != '?' {
                return false;
            }
        }
    }
    true
}

fn find_code_length(chars: Vec<char>) -> Option<u64> {
    for code_length in 1..=chars.len() {
        if code_length_valid(&chars, code_length) {
            return Some(code_length as u64);
        }
    }
    None
}

fn solve_a(input: &str) -> u64 {
    let mut solution = 0;
    let Ok((_, lines)) = parse(input) else {
        panic!("could not parse '{input}'")
    };
    for chars in lines {
        if let Some(length) = find_code_length(chars.clone()) {
            solution += length;
        } else {
            println!("no code found for {}", chars.clone().iter().join(""));
            return 0;
        }
    }
    solution
}

fn solve_b(input: &str) -> u64 {
    let Ok((_, parsed)) = parse(input) else {
        panic!("could not parse '{input}'")
    };
    let big_line = parsed.iter().map(|line| line.iter().join("")).join("");
    find_code_length(big_line.chars().collect()).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_a() {
        assert_eq!(find_code_length("??bg?v??".chars().collect()), Some(4));
        assert_eq!(find_code_length("rgbrgbrgbr".chars().collect()), Some(3));
        assert_eq!(find_code_length("?rv".chars().collect()), Some(2));
        assert_eq!(find_code_length("o??v???y".chars().collect()), Some(5));
        assert_eq!(find_code_length("??bg?v??".chars().collect()), Some(4));
        assert_eq!(find_code_length("bbbb".chars().collect()), Some(1));
    }
}
