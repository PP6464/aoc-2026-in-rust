use std::fs::{File, read_to_string};
use std::io::{self, BufRead, BufReader};

pub fn get_input_string(day: u8) -> io::Result<String> {
    Ok(read_to_string(format!("inputs/day{day}.txt"))?
        .trim()
        .to_string())
}

pub fn get_test_input_string(day: u8) -> io::Result<String> {
    Ok(read_to_string(format!("inputs/day{day}-test.txt"))?
        .trim()
        .to_string())
}

pub fn get_input_lines(day: u8) -> io::Result<impl Iterator<Item = String>> {
    let file = File::open(format!("inputs/day{day}.txt"))?;
    let reader = BufReader::new(file);
    Ok(reader.lines().map_while(Result::ok))
}

pub fn get_test_input_lines(day: u8) -> io::Result<impl Iterator<Item = String>> {
    let file = File::open(format!("inputs/day{day}-test.txt"))?;
    let reader = BufReader::new(file);
    Ok(reader.lines().map_while(Result::ok))
}
