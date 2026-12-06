use std::process;

fn main() {
    let (year, day) = aoc::parse_args();
    let input = aoc::utils::input::get(year, day);
    println!(" ----------------------------");
    println!(" |   AdventOfCode {}/{:0>2}   |", year, day);
    println!(" ----------------------------");

    if !aoc::run(year, day, &input) {
        eprintln!("Error: {}/{:0>2} is not implemented", year, day);
        process::exit(1);
    }
}
