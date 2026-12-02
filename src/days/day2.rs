use std::{collections::HashMap, io};

use crate::utils::utils::get_input_string;

fn part1(program: &str) {
    let waypoints = "roygbv";
    let mut cur_pos = 0i32;
    let mut total_dist = 0i32;

    for waypoint in program.chars() {
        let new_pos = waypoints.chars().position(|w| w == waypoint).unwrap() as i32;
        let mut dist = new_pos - cur_pos;

        if dist <= 0 {
            dist += waypoints.len() as i32;
        }

        total_dist += dist;
        cur_pos = new_pos;
    }

    println!("{total_dist}");
}

pub fn day2() -> io::Result<()> {
    let input = get_input_string(2)?;

    part1(&input);

    // Construct a bag of the characters
    let mut bag = HashMap::new();

    input.chars().for_each(|c| {
        bag.entry(c)
            .and_modify(|v| {
                *v += 1;
            })
            .or_insert(1);
    });

    // Construct the best program
    let mut best_program = String::with_capacity(input.len());
    let best_order = "rvbgyo";

    for c in best_order.chars() {
        (0..*bag.get(&c).unwrap_or(&0)).for_each(|_| {
            best_program.push(c);
        });
    }

    part1(&best_program);

    Ok(())
}
