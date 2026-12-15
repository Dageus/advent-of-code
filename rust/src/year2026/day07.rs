use std::collections::{HashMap, HashSet, VecDeque};

const EPS: f64 = 1e-9;

#[derive(Debug, Clone, Copy)]
pub struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn from_coordinates(s: &str) -> Self {
        let (xs, ys) = s.split_once(",").expect("coordinate pair");
        let x = xs.parse::<i64>().expect("valid number");
        let y = ys.parse::<i64>().expect("valid number");
        Self { x, y }
    }

    fn plus(self, other: Point) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Constraint<'a> {
    At(Point),
    Offset(&'a str, Point),
    Between(&'a str, &'a str),
}

pub struct Line<'a> {
    id: &'a str,
    constraint: Constraint<'a>,
}

impl<'a> Line<'a> {
    fn names(&self) -> Vec<&'a str> {
        match self.constraint {
            Constraint::At(_) => vec![self.id],
            Constraint::Offset(a, _) => vec![self.id, a],
            Constraint::Between(a, b) => vec![self.id, a, b],
        }
    }
}

impl Line<'_> {
    fn equation(&self, cols: &HashMap<&str, usize>) -> (Vec<f64>, [f64; 2]) {
        let mut row = vec![0.0; cols.len()];
        row[cols[self.id]] += 1.0;

        let rhs = match self.constraint {
            Constraint::At(p) => [p.x as f64, p.y as f64],
            Constraint::Offset(a, d) => {
                row[cols[a]] -= 1.0;
                [d.x as f64, d.y as f64]
            }
            Constraint::Between(a, b) => {
                row[cols[self.id]] += 1.0;
                row[cols[a]] -= 1.0;
                row[cols[b]] -= 1.0;
                [0.0, 0.0]
            }
        };
        (row, rhs)
    }
}

pub fn parse(input: &str) -> Vec<Line<'_>> {
    let mut lines = Vec::new();

    for l in input.lines() {
        let parts: Vec<_> = l.split_whitespace().collect();
        let id = parts[0];
        let c = match parts[2] {
            "at" => Constraint::At(Point::from_coordinates(parts[3])),
            "between" => Constraint::Between(parts[3], parts[5]),
            _ => Constraint::Offset(parts[4], Point::from_coordinates(parts[2])),
        };
        lines.push(Line { id, constraint: c });
    }

    lines
}

fn solve(constraints: &HashMap<&str, Constraint>, target: &str) -> Point {
    match &constraints[target] {
        Constraint::At(p) => *p,
        Constraint::Offset(id, p) => solve(constraints, id).plus(*p),
        Constraint::Between(a, b) => {
            let pa = solve(constraints, a);
            let pb = solve(constraints, b);
            Point::new((pa.x + pb.x) / 2, (pa.y + pb.y) / 2)
        }
    }
}

pub fn part1(constraints: &[Line]) -> String {
    let c: HashMap<&str, Constraint> = constraints.iter().map(|l| (l.id, l.constraint)).collect();
    let p = solve(&c, "SHOVEL");
    format!("{},{}", p.x, p.y)
}

fn filter_lines<'b, 'a>(lines: &'b [Line<'a>], target: &str) -> Vec<&'b Line<'a>> {
    let mut appears_in: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, line) in lines.iter().enumerate() {
        for name in line.names() {
            appears_in.entry(name).or_default().push(i);
        }
    }

    let mut seen_names = HashSet::from([target]);
    let mut keep = vec![false; lines.len()];
    let mut q = VecDeque::from([target]);

    while let Some(name) = q.pop_front() {
        let Some(indices) = appears_in.get(name) else {
            continue;
        };
        for &i in indices {
            if keep[i] {
                continue;
            }
            keep[i] = true;
            for other in lines[i].names() {
                if seen_names.insert(other) {
                    q.push_back(other);
                }
            }
        }
    }

    lines
        .iter()
        .zip(keep)
        .filter(|&(_, k)| k)
        .map(|(line, _)| line)
        .collect()
}

fn pivot_row(matrix: &[Vec<f64>], col: usize, from: usize) -> Option<usize> {
    (from..matrix.len())
        .filter(|&r| matrix[r][col].abs() > EPS)
        .max_by(|&a, &b| matrix[a][col].abs().total_cmp(&matrix[b][col].abs()))
}

pub fn part2(lines: &[Line]) -> String {
    let lines = filter_lines(lines, "X");

    let mut cols: HashMap<&str, usize> = HashMap::new();
    for line in &lines {
        for name in line.names() {
            let next = cols.len();
            cols.entry(name).or_insert(next);
        }
    }

    let (mut m, mut rhs): (Vec<Vec<f64>>, Vec<[f64; 2]>) =
        lines.iter().map(|line| line.equation(&cols)).unzip();

    let width = cols.len();

    let mut next = 0;
    for col in 0..width {
        let Some(pr) = pivot_row(&m, col, next) else {
            continue;
        };
        m.swap(next, pr);
        rhs.swap(next, pr);

        let p = m[next][col];
        for v in m[next].iter_mut() {
            *v /= p;
        }
        for v in rhs[next].iter_mut() {
            *v /= p;
        }

        let pivot = m[next].clone();
        let pivot_rhs = rhs[next];
        for r in 0..m.len() {
            if r == next {
                continue;
            }
            let f = m[r][col];
            if f.abs() < EPS {
                continue;
            }
            for (v, p) in m[r].iter_mut().zip(&pivot) {
                *v -= f * p;
            }
            for (v, p) in rhs[r].iter_mut().zip(&pivot_rhs) {
                *v -= f * p;
            }
        }
        next += 1;
    }

    let cx = cols["X"];

    for r in 0..width {
        if (m[r][cx] - 1.0).abs() < EPS {
            return format!("{},{}", rhs[r][0], rhs[r][1]);
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day07.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day07.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "10185,13797");
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), "");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "");
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), "");
    }
}
