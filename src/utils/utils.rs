use std::io::{self, BufRead, BufReader};
use std::fs::{File, read_to_string};

pub fn get_input_string(day: u8) -> io::Result<String> {
    read_to_string(format!("inputs/day{day}.txt"))
}

pub fn get_input_lines(day: u8) -> io::Result<impl Iterator<Item = String>> {
    let file = File::open(format!("inputs/day{day}.txt"))?;
    let reader = BufReader::new(file);
    Ok(reader.lines().map_while(Result::ok))
}

