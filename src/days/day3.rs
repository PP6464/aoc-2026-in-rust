use std::io;

use crate::utils::utils::get_input_lines;

pub fn day3() -> io::Result<()> {
    let input = get_input_lines(3)?;
    let mut vertices: Vec<(i32, i32)> = vec![];

    input.enumerate().for_each(|(row, contents)| {
        contents
            .chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .for_each(|(col, _)| {
                vertices.push((row as i32, col as i32));
            });
    });

    let mut squares = 0;

    for (tlr, tlc) in vertices.iter() {
        for (brr, brc) in vertices
            .iter()
            .filter(|(r, c)| c > tlc && r > tlr && c - tlc == r - tlr)
        {
            if vertices.contains(&(*tlr, *brc)) && vertices.contains(&(*brr, *tlc)) {
                squares += 1;
            }
        }
    }

    println!("{squares}");

    squares = 0;

    for (v1r, v1c) in vertices.iter() {
        for (v2r, v2c) in vertices.iter().filter(|(r, c)| r != v1r || c != v1c) {
            // v1 is the "top-left" and v2 is the "top-right"
            let (dr, dc) = (v2r - v1r, v2c - v1c); // v1->v2

            let v3 = (v1r + dc, v1c - dr);
            let v4 = (v2r + dc, v2c - dr);

            if vertices.contains(&v3) && vertices.contains(&v4) {
                squares += 1;
            }
        }
    }

    squares >>= 2; // Divide by 4 due to overcounting

    println!("{squares}");

    Ok(())
}
