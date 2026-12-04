use crate::utils::utils::get_input_lines;
use std::cmp::min;
use std::io;

fn total_length(s: String) -> usize {
    let line = s.as_bytes();
    let mut instr: Vec<Option<u8>> = vec![None; line.len()];

    for k in 1..=line.len() {
        let mut possible = true;

        for i in 0..=line.len() / k {
            let slice = &line[i * k..min(i * k + k, line.len())];

            for (idx, &lc) in slice.iter().enumerate() {
                if lc == b'?' {
                    continue;
                }

                match instr[idx] {
                    None => instr[idx] = Some(lc),
                    Some(c) => {
                        if c != lc {
                            possible = false;
                        }
                    }
                }
            }
        }

        if possible {
            return k;
        }

        instr.iter_mut().for_each(|s| *s = None);
    }

    s.len()
}

pub fn day4() -> io::Result<()> {
    let input = get_input_lines(4)?;
    println!(
        "{}",
        input.fold(0, |acc, line_str| { acc + total_length(line_str) })
    );

    let mut entire_barcode = String::with_capacity(100_000);
    get_input_lines(4)?.for_each(|s| entire_barcode.push_str(&s));

    println!("{}", total_length(entire_barcode));

    Ok(())
}
