use std::io::{self, BufRead, Error, ErrorKind, stdin};

use aoc_2026_in_rust::days;

fn main() -> io::Result<()> {
    let mut handle = stdin().lock();
    let mut input = String::new();

    println!("Welcone to my AoC 2026 solutions in Rust! :)\nPlease enter a day below:");

    handle.read_line(&mut input)?;

    let day = input
        .trim()
        .parse::<u8>()
        .map_err(|_| Error::new(ErrorKind::InvalidInput, "Invalid number"))?;

    match day {
        1 => days::day1::day1(),
        2 => days::day2::day2(),
        3 => days::day3::day3(),
        4 => days::day4::day4(),
        5 => days::day5::day5(),
        6 => days::day6::day6(),
        7 => days::day7::day7(),
        8 => days::day8::day8(),
        _ => Err(Error::new(
            ErrorKind::NotFound,
            format!("Could not find day: {day}"),
        )),
    }
}
