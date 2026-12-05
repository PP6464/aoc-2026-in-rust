use std::{
    collections::{HashSet, VecDeque},
    io::{self, Error, ErrorKind},
    str::FromStr,
};

use crate::utils::utils::get_input_string;

struct Button {
    action: Box<dyn Fn(i32) -> i32>,
}

impl FromStr for Button {
    type Err = io::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();

        if bytes.len() < 3 || bytes[0] != b'[' || *bytes.last().unwrap() != b']' {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "Invalid button description",
            ));
        }

        // [A]
        if bytes[1].is_ascii_digit() && bytes.len() == 3 {
            let digit = bytes[1] - b'0';
            return Ok(Button {
                action: Box::new(move |x| x * 10 + digit as i32),
            });
        }

        // [A->B]
        if bytes[1].is_ascii_digit()
            && bytes.len() == 6
            && bytes[2] == b'-'
            && bytes[3] == b'>'
            && bytes[4].is_ascii_digit()
        {
            let to_replace = bytes[1] - b'0';
            let replace_with = bytes[4] - b'0';
            let action = move |x: i32| {
                let to_str = x.to_string();

                to_str
                    .replace(&to_replace.to_string(), &replace_with.to_string())
                    .parse::<i32>()
                    .unwrap()
            };

            return Ok(Button {
                action: Box::new(action),
            });
        }

        // [*A]
        if bytes[1] == b'*' && bytes.len() == 4 && bytes[2].is_ascii_digit() {
            let digit = bytes[2] - b'0';
            return Ok(Button {
                action: Box::new(move |x| x * digit as i32),
            });
        }

        // [/A]
        if bytes[1] == b'/' && bytes.len() == 4 && bytes[2].is_ascii_digit() {
            let digit = bytes[2] - b'0';
            return Ok(Button {
                action: Box::new(move |x| x / digit as i32),
            });
        }

        // [oct]
        if bytes.len() == 5 && bytes[1..4] == *"oct".as_bytes() {
            return Ok(Button {
                action: Box::new(|x| format!("{x:o}").parse().unwrap()),
            });
        }

        // [bksp]
        if bytes.len() == 6 && bytes[1..5] == *"bksp".as_bytes() {
            return Ok(Button {
                action: Box::new(|x| x / 10),
            });
        }

        Err(Error::new(
            ErrorKind::InvalidInput,
            "Invalid button description",
        ))
    }
}

pub fn day5() -> io::Result<()> {
    let input = get_input_string(5)?;
    let buttons = input
        .split(" ")
        .map(str::parse::<Button>)
        .filter_map(Result::ok)
        .collect::<Vec<_>>();

    let mut seen = HashSet::from([0]);
    let mut copy = HashSet::<i32>::new();

    // Press one button
    for b in buttons.iter() {
        seen.insert((b.action)(0));
    }

    // Press two buttons
    for b in buttons.iter() {
        for &s in seen.iter() {
            copy.insert((b.action)(s));
        }
    }

    seen = seen.union(&copy).copied().collect();
    copy.clear();

    // Press three buttons
    for b in buttons.iter() {
        for &s in seen.iter() {
            copy.insert((b.action)(s));
        }
    }

    seen = seen.union(&copy).copied().collect();
    copy.clear();

    println!("{}", seen.iter().sum::<i32>());

    // Part 2 - BFS the possible results
    let mut sum = 0i32;
    let mut queue = VecDeque::with_capacity(128);
    queue.push_front(0);

    // Reset seen
    seen.clear();
    seen.insert(0);

    while let Some(n) = queue.pop_front() {
        for b in buttons.iter() {
            let res = (b.action)(n);

            if res.to_string().len() < 5 && seen.insert(res) {
                sum += res;
                queue.push_back(res);
            }
        }
    }

    println!("{sum}");

    Ok(())
}
