use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn get(grid: &Vec<&str>, r: i32, c: i32) -> Option<u8> {
    if r < 0 || c < 0 || r >= grid.len() as i32 || c >= grid[0].len() as i32 {
        return None;
    }
    Some(grid[r as usize].as_bytes()[c as usize]).filter(|&b| b != b'#')
}

fn find(region: &[&str], c: u8) -> Vec<(i32, i32)> {
    region
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.bytes()
                .enumerate()
                .filter(|&(_, s)| s == c)
                .map(move |(j, _)| (i as i32, j as i32))
        })
        .collect()
}

pub fn parse(input: &str) -> Vec<Vec<&str>> {
    input
        .lines()
        .collect::<Vec<&str>>()
        .split(|line| line.is_empty())
        .map(|group| group.to_vec())
        .collect()
}

fn solve(region: &Vec<&str>, start_points: Vec<(i32, i32)>) -> HashMap<(i32, i32), u64> {
    let mut q: VecDeque<(i32, i32, u64)> = start_points.iter().map(|&(r, c)| (r, c, 0)).collect();
    let mut seen: HashSet<(i32, i32)> = start_points.into_iter().collect();

    let mut distances: HashMap<(i32, i32), u64> = q.iter().map(|&(r, c, _)| ((r, c), 0)).collect();

    while let Some((r, c, cost)) = q.pop_front() {
        for (dr, dc) in DIRS {
            let pos = get(&region, r + dr, c + dc);
            if !seen.insert((r + dr, c + dc)) {
                continue;
            }
            match pos {
                Some(b'@') => {
                    distances.insert((r + dr, c + dc), cost + 1);
                }
                Some(b'.') => {
                    distances.insert((r + dr, c + dc), cost + 1);
                }
                _ => continue,
            }
            q.push_back((r + dr, c + dc, cost + 1));
        }
    }

    distances
}

pub fn part1(regions: &Vec<Vec<&str>>) -> u64 {
    let mut res = 1;

    for r in regions {
        let init = find(r, b'S');

        let d = solve(&r, init);
        let v: u64 = find(r, b'@').iter().map(|p| d[p]).sum();
        res *= v;
    }

    res
}

pub fn part2(regions: &Vec<Vec<&str>>) -> u64 {
    let mut res = 1;

    for r in regions {
        let init = find(r, b'@');

        let mut seen: HashSet<Vec<(i32, i32)>> = HashSet::new();
        let d = solve(&r, find(r, b'S'));

        let h = |positions: &[(i32, i32)]| positions.iter().map(|p| d[p]).max().unwrap();

        let mut q = BinaryHeap::new();
        q.push((Reverse(h(&init)), 0u64, init));

        while let Some((_, g, robots)) = q.pop() {
            if !seen.insert(robots.clone()) {
                continue;
            }

            if robots
                .iter()
                .all(|&(row, col)| r[row as usize].as_bytes()[col as usize] == b'S')
            {
                res *= g;
                break;
            }

            for (dr, dc) in DIRS {
                let mut next = robots.clone();
                for (idx, &(row, col)) in robots.iter().enumerate() {
                    if get(r, row + dr, col + dc).is_some() {
                        next[idx] = (row + dr, col + dc);
                    }
                }
                q.push((Reverse(g + 1 + h(&next)), g + 1, next));
            }
        }
    }

    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day10.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day10.input");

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
