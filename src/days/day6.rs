use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

use crate::utils::utils::get_input_lines;

fn bfs_dist(adj_list: &HashMap<i32, HashSet<i32>>, start: i32, end: i32) -> i32 {
    if start == end {
        return 0;
    }

    let mut queue = VecDeque::new();
    let mut seen = HashSet::from([start]);

    for &x in &adj_list[&start] {
        queue.push_back((1, x));
        seen.insert(x);
    }

    while let Some((dist, value)) = queue.pop_front() {
        if value == end {
            return dist;
        }

        for &x in &adj_list[&value] {
            if !seen.contains(&x) {
                seen.insert(x);
                queue.push_back((dist + 1, x));
            }
        }
    }

    0
}

pub fn day6() -> io::Result<()> {
    let input = get_input_lines(6)?;

    // Construct a hashmap of who is connected to who
    let mut connected = HashMap::<i32, HashSet<i32>>::new();

    input.for_each(|line| {
        let (first_dig_str, other_digs_str): (Vec<(usize, &str)>, Vec<(usize, &str)>) =
            line.split("-").enumerate().partition(|(i, _)| *i == 0);

        let first_dig = first_dig_str
            .iter()
            .map(|(_, c)| c)
            .cloned()
            .collect::<String>()
            .parse::<i32>()
            .unwrap();
        let other_digs = other_digs_str
            .iter()
            .map(|(_, c)| c)
            .cloned()
            .collect::<String>()
            .trim()
            .split(",")
            .map(str::parse)
            .filter_map(Result::ok)
            .collect::<HashSet<i32>>();

        connected
            .entry(first_dig)
            .and_modify(|s| s.extend(other_digs.iter()))
            .or_insert(other_digs.clone());

        for od in other_digs {
            connected
                .entry(od)
                .and_modify(|s| {
                    s.insert(first_dig);
                })
                .or_insert(HashSet::from([first_dig]));
        }
    });

    let connected_clone = connected.clone(); // For Part 2

    loop {
        let mut to_remove = Vec::new();

        for (&num, connected_to) in connected.iter() {
            if connected_to
                .iter()
                .filter(|x| connected.contains_key(x))
                .count()
                != 4
            {
                // Cannot be the middle
                to_remove.push(num);
            }
        }

        for k in to_remove {
            connected.remove(&k);
        }

        if connected.len() == 1 {
            break;
        }
    }

    connected.keys().for_each(|x| println!("{x}"));

    connected = connected_clone;

    // Find the corners
    let corners = connected
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| k)
        .copied()
        .collect::<Vec<_>>();

    // Calculate N, C, D where N is the side length, and C and D are adjacent corners
    let dists = corners
        .iter()
        .copied()
        .flat_map(|k1| {
            let connected_ref = &connected;
            corners
                .iter()
                .copied()
                .filter(move |&k2| k2 != k1)
                .map(move |k2| ((k1, k2), bfs_dist(connected_ref, k1, k2)))
        })
        .collect::<HashMap<_, _>>();

    let ((c, d), n) = dists.iter().min_by_key(|&(_, &d)| d).unwrap();

    // Find the coordinates of 1, 2, 3 and 2026 using C as the origin and D as a "top-right"
    let (d1c, d1d) = (bfs_dist(&connected, 1, *c), bfs_dist(&connected, 1, *d));
    let (d2c, d2d) = (bfs_dist(&connected, 2, *c), bfs_dist(&connected, 2, *d));
    let (d3c, d3d) = (bfs_dist(&connected, 3, *c), bfs_dist(&connected, 3, *d));
    let (d2026c, d2026d) = (bfs_dist(&connected, 2026, *c), bfs_dist(&connected, 2026, *d));

    let (x1, y1) = ((d1c + d1d - n) / 2, (d1c - d1d + n) / 2);
    let (x2, y2) = ((d2c + d2d - n) / 2, (d2c - d2d + n) / 2);
    let (x3, y3) = ((d3c + d3d - n) / 2, (d3c - d3d + n) / 2);
    let (x2026, y2026) = ((d2026c + d2026d - n) / 2, (d2026c - d2026d + n) / 2);

    // Find the change of basis matrix
    let det = (x2 - x1) * (y3 - y1) - (x3 - x1) * (y2 - y1);
    let b_from_e_cur_unscaled = [[y3 - y1, x1 - x3], [y1 - y2, x2 - x1]];

    // [1->2 | 1->3] for the coordinates they should be at
    let e_exp_from_b = [[-18, 9], [29, 5]];

    let e_exp_from_e_cur = [
        [
            (e_exp_from_b[0][0] * b_from_e_cur_unscaled[0][0]
                + e_exp_from_b[0][1] * b_from_e_cur_unscaled[1][0])
                / det,
            (e_exp_from_b[0][0] * b_from_e_cur_unscaled[0][1]
                + e_exp_from_b[0][1] * b_from_e_cur_unscaled[1][1])
                / det,
        ],
        [
            (e_exp_from_b[1][0] * b_from_e_cur_unscaled[0][0]
                + e_exp_from_b[1][1] * b_from_e_cur_unscaled[1][0])
                / det,
            (e_exp_from_b[1][0] * b_from_e_cur_unscaled[0][1]
                + e_exp_from_b[1][1] * b_from_e_cur_unscaled[1][1])
                / det,
        ],
    ];

    let (dx, dy) = (x2026 - x1, y2026 - y1);
    let ans = (47 + e_exp_from_e_cur[0][0] * dx + e_exp_from_e_cur[0][1] * dy, 30 + e_exp_from_e_cur[1][0] * dx + e_exp_from_e_cur[1][1] * dy);

    println!("{ans:?}");

    Ok(())
}
