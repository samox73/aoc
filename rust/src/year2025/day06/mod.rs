extern crate test;

use std::iter::zip;

use itertools::Itertools;
use ndarray::Array2;
use nom::{
    character::complete::{newline, one_of, space0, space1, u64},
    multi::{many1, many_m_n, separated_list1},
    sequence::{preceded, terminated, tuple},
    IResult,
};

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 06);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 06);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn parse(input: &str) -> IResult<&str, (Vec<Vec<u64>>, Vec<char>)> {
    let number_line = terminated(preceded(space0, separated_list1(space1, u64)), newline);
    let ops_line = preceded(space0, separated_list1(space1, one_of("+-/*")));
    tuple((many1(number_line), ops_line))(input)
}

fn solve_a(input: &str) -> u64 {
    let mut solution = 0;
    let Ok((_, (numbers, ops))) = parse(&input) else {
        panic!("could not parse '{input}'")
    };
    let nrows = numbers.len();
    let ncols = numbers[0].len();
    let values = numbers.iter().flatten().collect();
    let numbers = Array2::from_shape_vec((nrows, ncols), values).unwrap();
    let numbers = numbers.t();
    for (nums, op) in zip(numbers.rows(), ops) {
        solution += match op {
            '+' => nums.iter().map(|x| **x).sum::<u64>(),
            '*' => nums.iter().map(|x| **x).product::<u64>(),
            _ => unreachable!(),
        };
    }
    solution
}

// splits the ops from the numbers and transposes the numbers
fn split_transpose(input: &str) -> (Array2<char>, &str) {
    let (values, ops) = input.trim_end().rsplit_once("\n").unwrap();
    let numbers = values.lines().collect_vec();
    let ncols = numbers[0].chars().collect_vec().len();
    let nrows = numbers.len();
    println!("{ncols}");
    println!("{nrows}");
    let values = values.replace("\n", "").chars().collect_vec();
    let numbers = Array2::from_shape_vec((nrows, ncols), values)
        .unwrap()
        .t()
        .to_owned();
    (numbers, ops)
}

fn parse_b_ops(ops: &str) -> IResult<&str, Vec<char>> {
    preceded(space0, separated_list1(space1, one_of("+-/*")))(ops)
}

fn parse_b_nums(nums: &str) -> IResult<&str, Vec<Vec<u64>>> {
    let number_line = terminated(preceded(space0, u64), space0);
    let number_group = many1(terminated(number_line, newline));
    separated_list1(many1(terminated(space0, newline)), number_group)(nums)
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let mut solution = 0;
    let (numbers, ops) = split_transpose(&input);
    let numbers = numbers
        .rows()
        .into_iter()
        .map(|row| row.iter().collect::<String>())
        .join("\n");
    println!("ops: {ops}");
    println!("numbers: {numbers}");
    let Ok((_, ops)) = parse_b_ops(ops) else {
        panic!("could not parse ops: '{ops}'");
    };
    let numbers = numbers + "\n"; // needed for parser
    let Ok((_, numbers)) = parse_b_nums(&numbers) else {
        panic!("could not parse numbers: '{numbers}'");
    };
    for (nums, op) in zip(numbers, ops) {
        println!("{op} -> {nums:?}");
        solution += match op {
            '+' => nums.iter().map(|x| x).sum::<u64>(),
            '*' => nums.iter().map(|x| x).product::<u64>(),
            _ => unreachable!(),
        };
    }
    solution
}
