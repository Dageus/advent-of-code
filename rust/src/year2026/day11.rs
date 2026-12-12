const LEFT: usize = 2;
const OPERATOR: usize = 3;
const RIGHT: usize = 4;
const COMPARISON: usize = 7;
const COMPARATOR: usize = 8;

pub fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

fn value(token: &str, acc: i64) -> i64 {
    if token == "acc" {
        acc
    } else {
        token.parse().expect("should be a number")
    }
}

pub fn part1(program: &Vec<&str>) -> i64 {
    let mut total = 2026;

    for line in program {
        let parts: Vec<&str> = line.split_whitespace().collect();

        let mut computes = true;

        if parts.len() > 5 {
            let num = value(parts[COMPARATOR], total);

            if parts[COMPARISON] == ">" {
                computes = total > num;
            } else if parts[COMPARISON] == "<" {
                computes = total < num;
            }
        }

        if computes {
            total = compute(total, parts[LEFT], parts[OPERATOR], parts[RIGHT]);
        }
    }

    total
}

fn compute(acc: i64, left: &str, operator: &str, right: &str) -> i64 {
    match operator {
        "+" => return acc + right.parse::<i64>().expect("right should be a number"),
        "-" => return left.parse::<i64>().expect("left should be a number") - acc,
        _ => unreachable!(),
    }
}

fn extract_comp<'a>(parts: &[&'a str]) -> Option<(&'a str, i64)> {
    if parts.len() <= 5 {
        return None;
    }

    Some((parts[COMPARISON], value(parts[COMPARATOR], 0)))
}

fn cut_true((lo, hi): (i64, i64), cmp: &str, y: i64) -> Option<(i64, i64)> {
    let (lo, hi) = match cmp {
        "<" => (lo, hi.min(y - 1)),
        ">" => (lo.max(y + 1), hi),
        _ => unreachable!(),
    };
    (lo <= hi).then_some((lo, hi))
}

fn cut_false((lo, hi): (i64, i64), cmp: &str, y: i64) -> Option<(i64, i64)> {
    let (lo, hi) = match cmp {
        "<" => (lo.max(y), hi),
        ">" => (lo, hi.min(y)),
        _ => unreachable!(),
    };
    (lo <= hi).then_some((lo, hi))
}

pub fn part2(program: &Vec<&str>) -> i64 {
    let target = 2026;

    let mut candidates: Vec<(i64, i64)> = vec![(target, target)];

    for line in program.iter().rev() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        let mut next = Vec::new();

        let num = if parts[LEFT] == "acc" {
            value(parts[RIGHT], 0)
        } else {
            value(parts[LEFT], 0)
        };

        let op = parts[OPERATOR];

        for &(lo, hi) in &candidates {
            let undone = match op {
                "+" => (lo - num, hi - num),
                "-" => (num - hi, num - lo),
                _ => unreachable!(),
            };

            let cond = extract_comp(&parts);
            match cond {
                None => next.push(undone),
                Some((cmp, y)) => {
                    next.extend(cut_true(undone, cmp, y));
                    next.extend(cut_false((lo, hi), cmp, y));
                }
            }
        }

        next.sort_unstable();
        let mut merged: Vec<(i64, i64)> = Vec::new();
        for (lo, hi) in next {
            match merged.last_mut() {
                Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
                _ => merged.push((lo, hi)),
            }
        }
        candidates = merged;
    }

    let mut total = 0;

    for (lo, hi) in candidates {
        total += hi - lo + 1;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day11.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day11.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&mut parse(EXAMPLE)), 48384);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&mut parse(INPUT)), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 0);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), 0);
    }
}
