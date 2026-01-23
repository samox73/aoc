extern crate test;

use ndarray::{array, Array2};
use ndarray_conv::*;
use nom::{
    character::complete::{line_ending, one_of},
    combinator::map,
    multi::{many1, separated_list1},
    IResult,
};

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 04);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2025, 04);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn parse_line(input: &str) -> IResult<&str, Vec<u64>> {
    many1(map(one_of("@."), |c| if c == '@' { 1 } else { 0 }))(input)
}

fn parse_grid(input: &str) -> IResult<&str, Array2<u64>> {
    let (input, rows) = separated_list1(line_ending, parse_line)(input)?;
    let nrows = rows.len();
    let ncols = rows[0].len();
    let flat: Vec<u64> = rows.into_iter().flatten().collect();
    Ok((input, Array2::from_shape_vec((nrows, ncols), flat).unwrap()))
}

fn solve_a(input: &str) -> u64 {
    let Ok((_, grid)) = parse_grid(&input) else {
        panic!("could not parse '{input}'")
    };
    let kernel = array![[1, 1, 1], [1, 0, 1], [1, 1, 1]];
    let result = grid
        .conv(&kernel, ConvMode::Same, PaddingMode::Zeros)
        .unwrap();
    grid.iter()
        .zip(result.iter())
        .filter(|(&g, &r)| g == 1 && r < 4)
        .count() as u64
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let Ok((_, mut grid)) = parse_grid(&input) else {
        panic!("could not parse '{input}'")
    };
    let mut solution = 0;
    let mut previous_count = 0;
    let mut count = grid.iter().filter(|&v| *v == 1).count() as u64;
    let kernel = array![[1, 1, 1], [1, 0, 1], [1, 1, 1]];
    while previous_count != count {
        previous_count = count;
        let result = grid
            .conv(&kernel, ConvMode::Same, PaddingMode::Zeros)
            .unwrap();
        grid = ndarray::Zip::from(&grid)
            .and(&result)
            .map_collect(|&g, &r| if g == 1 && r >= 4 { 1u64 } else { 0u64 });
        count = grid.iter().filter(|&g| *g == 1).count() as u64;
        let removed = previous_count - count;
        solution += removed;
    }
    return solution;
}
