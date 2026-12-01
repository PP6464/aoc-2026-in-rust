use std::collections::HashMap;
use std::io::{self, Error, ErrorKind};
use crate::utils::utils::get_input_lines;

pub fn day1() -> io::Result<()> {
    let mut bag = HashMap::<u32, u32>::new();

    for line in get_input_lines(1)? {
        if !line.is_empty() {
            let value = line
                .parse::<u32>()
                .map_err(|_| Error::new(ErrorKind::InvalidInput, "Invalid number given"))?;

            bag.entry(value).and_modify(|x| *x += 1).or_insert(1);
        }
    }

    let mut sorted_by_occurence = bag.iter().collect::<Vec<_>>();
    sorted_by_occurence.sort_by_key(|(_, occ)| **occ);

    println!(
        "{:?}",
        sorted_by_occurence
            .iter()
            .take(3)
            .map(|(key, _)| *key)
            .product::<u32>()
    );
    println!(
        "{:?}",
        sorted_by_occurence
            .iter()
            .rev()
            .take(3)
            .map(|(key, _)| *key)
            .product::<u32>()
    );

    Ok(())
}
