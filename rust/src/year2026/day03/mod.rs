extern crate test;

use owo_colors::OwoColorize;
use pathfinding::matrix::Matrix;

#[bench]
pub fn bench_a(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 3);
    b.iter(|| solve_a(&input));
}

#[bench]
pub fn bench_b(b: &mut test::Bencher) {
    let input = crate::utils::input::get(2026, 3);
    b.iter(|| solve_b(&input));
}

#[allow(dead_code)]
pub fn solve(input: &str) {
    println!("part a: {}", solve_a(input));
    println!("part b: {}", solve_b(input));
}

fn parse(input: &str) -> Matrix<u8> {
    Matrix::from_rows(input.lines().map(str::bytes)).unwrap()
}

#[allow(dead_code)]
fn print_grid(grid: &Matrix<u8>, row: usize, col: usize, diff: usize) {
    let corners = [
        (row, col),
        (row + diff, col),
        (row, col + diff),
        (row + diff, col + diff),
    ];
    for r in 0..grid.rows {
        for c in 0..grid.columns {
            let ch = grid[(r, c)] as char;
            if corners.contains(&(r, c)) {
                print!("{}", ch.bold().yellow());
            } else {
                print!("{ch}");
            }
        }
        println!();
    }
    println!();
}

fn solve_a(input: &str) -> u64 {
    let mut solution = 0;
    let grid = parse(input);
    for row in 0..grid.rows {
        for col in 0..grid.columns {
            let range = (grid.rows - row).min(grid.columns - col);
            for diff in 1..range {
                if grid[(row, col)] == b'#'
                    && grid[(row + diff, col)] == b'#'
                    && grid[(row, col + diff)] == b'#'
                    && grid[(row + diff, col + diff)] == b'#'
                {
                    solution += 1
                }
            }
        }
    }
    solution
}

#[allow(dead_code)]
fn solve_b(input: &str) -> u64 {
    let mut solution = 0;
    let grid = parse(input);
    for row in 0..grid.rows {
        for col in 0..grid.columns {
            if grid[(row, col)] != b'#' {
                continue;
            }
            let rr = (grid.rows - row) as isize;
            let rc = (grid.columns - col) as isize;
            for dr in 0..rr {
                for dc in 1..rc {
                    let pos = (row, col);
                    let is_tree = |d| {
                        grid.move_in_direction(pos, d)
                            .is_some_and(|p| grid[p] == b'#')
                    };
                    if [(dr, dc), (dc, -dr), (dr + dc, dc - dr)]
                        .into_iter()
                        .all(is_tree)
                    {
                        solution += 1;
                    }
                }
            }
        }
    }
    solution
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_a() {
        assert_eq!(
            solve_a(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
    }

    #[test]
    fn examples_b() {
        assert_eq!(
            solve_b(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );

        assert_eq!(
            solve_b(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );

        assert_eq!(
            solve_b(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
        assert_eq!(
            solve_b(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );

        assert_eq!(
            solve_b(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
