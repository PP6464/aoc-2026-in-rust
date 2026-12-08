use std::io;
use std::cmp::min;

use num_traits::ToPrimitive;

use crate::utils::utils::get_input_lines;

fn length(n: usize, seed_len: usize) -> usize {
    seed_len + ((n * (n + 1)) / 2)
}

fn find_value(seed: &str, n: usize, idx: usize) -> &str {
    if n == 0 {
        return &seed[idx..idx + 1];
    }

    if idx >= length(n - 1, seed.len()) {
        let cur_length = length(n, seed.len());

        return find_value(seed, n - 1, (n - 1) + (cur_length - (idx + 1)));
    }

    let mut new_n = (2.0 * idx as f64).sqrt().round().to_usize().unwrap();
    while length(new_n, seed.len()) <= idx {
        new_n += 1;
    }
    find_value(seed, min(new_n, n-1), idx)
}

pub fn day8() -> io::Result<()> {
    let input = get_input_lines(8)?.collect::<Vec<_>>();

    let pwd_length = input[2]
        .split(": ")
        .last()
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    let pwd_start = input[1]
        .split(": ")
        .last()
        .unwrap()
        .trim()
        .parse::<usize>()
        .unwrap();
    let mut seed = input[0].split(": ").last().unwrap().trim().to_string();
    let min_length = pwd_start + pwd_length;
    let mut n = 0;

    while seed.len() < min_length {
        let to_copy = &seed[n..=2 * n].to_string();

        seed.extend(to_copy.chars().rev());

        n += 1;
    }

    println!("{}", &seed[pwd_start - 1..pwd_start - 1 + pwd_length]);

    seed = input[0].split(": ").last().unwrap().trim().to_string();
    let pwd_start = pwd_start + 100_000_000_000_000;
    let min_length = pwd_start + pwd_length;
    n = ((2.0 * min_length as f64).sqrt().round())
        .to_usize()
        .unwrap();

    for i in 0..pwd_length {
        print!("{}", find_value(&seed, n, pwd_start + i - 1));
    }

    println!("");

    Ok(())
}
