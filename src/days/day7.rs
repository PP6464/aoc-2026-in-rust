use crate::utils::utils::get_input_lines;
use num_rational::BigRational as Q;
use num_traits::{One, Zero};
use regex::regex;
use std::collections::HashMap;
use std::io;

fn find_coords(lines: &[String], point: &str) -> Option<(i32, i32)> {
    let coord_line = &lines
        .iter()
        .find(|l| l.starts_with(&format!("{point} is ")))?[point.len() + 4..];
    let at_regex = regex!(r"^at ([-\d]+),([-\d]+)\n?$");
    let between_regex = regex!(r"^between (\w+) and (\w+)\n?$");
    let from_regex = regex!(r"^([-+\d]+),([-+\d]+) from (\w+)\n?$");

    if at_regex.is_match(coord_line) {
        at_regex
            .captures_iter(coord_line)
            .map(|m| {
                let (_, [s1, s2]) = m.extract();
                Some((s1.parse().ok()?, s2.parse().ok()?))
            })
            .next()?
    } else if between_regex.is_match(coord_line) {
        between_regex
            .captures_iter(coord_line)
            .map(|m| {
                let (_, [p1, p2]) = m.extract();
                let (c1x, c1y) = find_coords(lines, p1)?;
                let (c2x, c2y) = find_coords(lines, p2)?;
                Some(((c1x + c2x) / 2, (c1y + c2y) / 2))
            })
            .next()?
    } else if from_regex.is_match(coord_line) {
        from_regex
            .captures_iter(coord_line)
            .map(|m| {
                let (_, [s1, s2, p]) = m.extract();
                let (cx, cy) = find_coords(lines, p)?;
                Some((cx + s1.parse::<i32>().ok()?, cy + s2.parse::<i32>().ok()?))
            })
            .next()?
    } else {
        None
    }
}

// sum(coeffs[name] * name) = rhs, with rhs holding [x, y]
struct Equation {
    coeffs: HashMap<String, Q>,
    rhs: [Q; 2],
}

impl Equation {
    fn new(terms: &[(&str, i32)], rhs: [i32; 2]) -> Self {
        let mut coeffs = HashMap::new();
        for &(name, c) in terms {
            *coeffs.entry(name.to_string()).or_insert_with(Q::zero) +=
                Q::from_integer(c.into());
        }
        coeffs.retain(|_, c| !c.is_zero());
        Equation {
            coeffs,
            rhs: rhs.map(|v| Q::from_integer(v.into())),
        }
    }

    // self -= f * other
    fn subtract(&mut self, other: &Equation, f: &Q) {
        for (name, c) in &other.coeffs {
            let entry = self.coeffs.entry(name.clone()).or_insert_with(Q::zero);
            *entry -= f * c;
            if entry.is_zero() {
                self.coeffs.remove(name);
            }
        }
        for i in 0..2 {
            self.rhs[i] -= f * &other.rhs[i];
        }
    }
}

fn solve(equations: Vec<Equation>, target: &str) -> Option<[Q; 2]> {
    let mut pivots: HashMap<String, Equation> = HashMap::new();

    for mut eq in equations {
        let known: Vec<String> = eq
            .coeffs
            .keys()
            .filter(|n| pivots.contains_key(*n))
            .cloned()
            .collect();
        for name in known {
            let f = eq.coeffs[&name].clone();
            eq.subtract(&pivots[&name], &f);
        }

        // nothing left: this equation was redundant
        let Some((pivot, lead)) = eq.coeffs.iter().next().map(|(n, c)| (n.clone(), c.clone()))
        else {
            assert!(eq.rhs.iter().all(Q::is_zero), "contradictory input");
            continue;
        };
        eq.coeffs.values_mut().for_each(|c| *c /= &lead);
        eq.rhs.iter_mut().for_each(|v| *v /= &lead);

        for other in pivots.values_mut() {
            if let Some(f) = other.coeffs.get(&pivot).cloned() {
                other.subtract(&eq, &f);
            }
        }
        pivots.insert(pivot, eq);
    }

    let row = pivots.get(target)?;
    // determined only if no free variables remain in its row
    (row.coeffs.len() == 1 && row.coeffs[target].is_one()).then(|| row.rhs.clone())
}

fn parse_equation(line: &str) -> Equation {
    let num = |s: &str| s.parse::<i32>().unwrap();
    let words: Vec<&str> = line.trim().split([' ', ',']).collect();

    match words[..] {
        [p, "is", "at", x, y] => Equation::new(&[(p, 1)], [num(x), num(y)]),
        [m, "is", "between", a, "and", b] => {
            Equation::new(&[(m, 2), (a, -1), (b, -1)], [0, 0])
        }
        [p, "is", dx, dy, "from", q] => {
            Equation::new(&[(p, 1), (q, -1)], [num(dx), num(dy)])
        }
        _ => panic!("unrecognised line: {line:?}"),
    }
}

pub fn day7() -> io::Result<()> {
    let input = get_input_lines(7)?;
    let lines = input.collect::<Vec<_>>();

    println!("{:?}", find_coords(&lines, "SHOVEL"));

    let equations: Vec<Equation> = lines.iter().map(|l| parse_equation(l)).collect();

    match solve(equations, "X") {
        Some([x, y]) => println!("{x},{y}"),
        None => println!("X is not determined by the input"),
    }

    Ok(())
}
