#![feature(test)]

/// Declares a year's day modules and generates `run(day, input) -> bool`
/// (false if the day is not registered). `bootstrap` appends entries here.
macro_rules! days {
    ($($n:literal => $m:ident),* $(,)?) => {
        $(pub mod $m;)*

        #[allow(unused_variables)]
        pub fn run(day: u8, input: &str) -> bool {
            match day {
                $($n => { $m::solve(input); true })*
                _ => false,
            }
        }
    };
}

/// Same as `days!`, one level up: declares the year modules and `run(year, day, input)`.
macro_rules! years {
    ($($n:literal => $m:ident),* $(,)?) => {
        $(pub mod $m;)*

        pub fn run(year: u16, day: u8, input: &str) -> bool {
            match year {
                $($n => $m::run(day, input),)*
                _ => false,
            }
        }
    };
}

pub mod utils;

years! {
    2015 => year2015,
    2023 => year2023,
    2024 => year2024,
    2025 => year2025,
    2026 => year2026,
}

/// Parses `<YEAR> <DAY>` from the command line, exiting with a usage message on bad input.
pub fn parse_args() -> (u16, u8) {
    let args: Vec<String> = std::env::args().collect();
    match (args.get(1).map(|a| a.parse()), args.get(2).map(|a| a.parse())) {
        (Some(Ok(year)), Some(Ok(day))) if args.len() == 3 && (1..=25).contains(&day) => (year, day),
        _ => {
            eprintln!("Usage: {} <YEAR> <DAY (1-25)>", args[0]);
            std::process::exit(1);
        }
    }
}
