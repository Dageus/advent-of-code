use std::collections::{HashMap, VecDeque};

pub fn parse(input: &str) -> HashMap<i32, Vec<i32>> {
    let lines: Vec<&str> = input.lines().collect();

    let mut grid: HashMap<i32, Vec<i32>> = HashMap::new();

    for l in lines {
        let (root, n) = l.split_once("-").unwrap();
        let neighbours: Vec<i32> = n
            .split(",")
            .into_iter()
            .map(|x| x.parse::<i32>().unwrap())
            .collect();

        grid.entry(root.parse::<i32>().unwrap())
            .or_default()
            .extend(&neighbours);
        for n in neighbours {
            grid.entry(n)
                .or_default()
                .push(root.parse::<i32>().unwrap());
        }
    }

    grid
}

pub fn part1(grid: &HashMap<i32, Vec<i32>>) -> i32 {
    let corners: Vec<i32> = grid
        .iter()
        .filter(|(_, x)| x.len() == 2)
        .map(|(&idx, _)| idx)
        .collect();

    let distance = bfs(grid, &corners);
    *distance.iter().max_by_key(|&(_, d)| d).unwrap().0
}

pub fn part2(grid: &HashMap<i32, Vec<i32>>) -> i32 {
    let known = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let target = 2026;

    let side = (grid.len() as i32).isqrt();
    let corners: Vec<i32> = grid
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&id, _)| id)
        .collect();

    let a = corners[0];
    let from_a = bfs(grid, &[a]);
    let b = *corners
        .iter()
        .find(|&&c| from_a[&c] as i32 == side - 1)
        .unwrap();
    let from_b = bfs(grid, &[b]);

    let own = |light: i32| {
        let (da, db) = (from_a[&light] as i32, from_b[&light] as i32);
        let x = (da - db + side - 1) / 2;
        (x, da - x)
    };

    for swap in [false, true] {
        for sx in [1, -1] {
            for sy in [1, -1] {
                let turn = |(x, y): (i32, i32)| {
                    let (x, y) = if swap { (y, x) } else { (x, y) };
                    (sx * x, sy * y)
                };

                let shifts: Vec<(i32, i32)> = known
                    .iter()
                    .map(|&(light, (px, py))| {
                        let (tx, ty) = turn(own(light));
                        (px - tx, py - ty)
                    })
                    .collect();

                if shifts.iter().all(|&shift| shift == shifts[0]) {
                    let (dx, dy) = shifts[0];
                    let (tx, ty) = turn(own(target));
                    let (x, y) = (tx + dx, ty + dy);
                    print!("{x}, {y}");
                    return 0;
                }
            }
        }
    }

    unreachable!()
}

fn bfs(grid: &HashMap<i32, Vec<i32>>, init_points: &[i32]) -> HashMap<i32, usize> {
    let mut distance: HashMap<i32, usize> = init_points.iter().map(|&x| (x, 0)).collect();
    let mut q: VecDeque<i32> = init_points.iter().copied().collect();

    while let Some(current) = q.pop_front() {
        let next = distance[&current] + 1;

        for &neighbour in &grid[&current] {
            if !distance.contains_key(&neighbour) {
                distance.insert(neighbour, next);
                q.push_back(neighbour);
            }
        }
    }

    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day06.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day06.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 6);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), 17893);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 35332647);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), 1628);
    }
}
