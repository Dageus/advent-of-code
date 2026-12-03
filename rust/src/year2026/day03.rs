use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    x: i32,
    y: i32,
}

pub fn parse(input: &str) -> HashSet<Point> {
    let lines = input.lines();
    let mut trees = HashSet::new();

    for (i, l) in lines.into_iter().enumerate() {
        for (j, c) in l.bytes().enumerate() {
            match c {
                b'#' => {
                    trees.insert(Point {
                        x: j as i32,
                        y: i as i32,
                    });
                }
                b'.' => continue,
                _ => unreachable!(),
            }
        }
    }

    trees
}

pub fn part1(trees: &HashSet<Point>) -> usize {
    let mut sum = 0;

    let values: Vec<_> = trees.iter().collect();

    for (i, t) in values.iter().enumerate() {
        for p in &values[i + 1..] {
            if t.y == p.y {
                let w = p.x.abs_diff(t.x);
                let square = trees.contains(&Point {
                    x: t.x,
                    y: t.y + w as i32,
                }) && trees.contains(&Point {
                    x: p.x,
                    y: p.y + w as i32,
                });

                sum += usize::from(square)
            }
        }
    }

    sum
}

pub fn part2(trees: &HashSet<Point>) -> usize {
    let mut sum = 0;

    let mut values: Vec<_> = trees.iter().collect();
    values.sort_unstable_by_key(|&k| (k.y, k.x));

    for (i, t) in values.iter().enumerate() {
        for p in &values[i + 1..] {
            // Only edges pointing strictly right (and, from the sort, never up).
            if t.x >= p.x {
                continue;
            }
            let perpendicular = Point {
                x: -(p.y - t.y),
                y: p.x - t.x,
            };
            let square = trees.contains(&Point {
                x: t.x + perpendicular.x,
                y: t.y + perpendicular.y,
            }) && trees.contains(&Point {
                x: p.x + perpendicular.x,
                y: p.y + perpendicular.y,
            });

            sum += usize::from(square)
        }
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_P1: &str = include_str!("../../../inputs/2026/day03.p1.sample");
    const EXAMPLE_P2: &str = include_str!("../../../inputs/2026/day03.p2.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day03.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE_P1)), 5);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), 413);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE_P2)), 5);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(INPUT)), 5);
    }
}
