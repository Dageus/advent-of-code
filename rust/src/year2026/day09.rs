use std::collections::VecDeque;

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

#[derive(Clone)]
pub struct Grid {
    cells: Vec<u8>,
    w: i32,
    h: i32,
}

impl Grid {
    fn idx(&self, r: i32, c: i32) -> usize {
        (r * self.w + c) as usize
    }

    fn pos(&self, i: usize) -> (i32, i32) {
        (i as i32 / self.w, i as i32 % self.w)
    }
}

fn get(grid: &Grid, r: i32, c: i32) -> Option<u8> {
    if r < 0 || c < 0 || r >= grid.h || c >= grid.w {
        return None;
    }
    Some(grid.cells[grid.idx(r, c)]).filter(|&b| b != b'#')
}

const PIECES: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];

const OPPOSITE: [usize; 4] = [1, 0, 3, 2];

fn opens(b: u8) -> [bool; 4] {
    match b {
        b'|' => [true, true, false, false],
        b'-' => [false, false, true, true],
        b'F' => [false, true, false, true],
        b'7' => [false, true, true, false],
        b'L' => [true, false, false, true],
        b'J' => [true, false, true, false],
        _ => [false; 4],
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Must,
    Cant,
    Unknown,
}

fn sides(grid: &Grid, r: i32, c: i32) -> [Side; 4] {
    std::array::from_fn(|i| {
        let (dr, dc) = DIRS[i];
        match get(grid, r + dr, c + dc) {
            None => Side::Cant,
            Some(b'.') => Side::Unknown,
            Some(b) if opens(b)[OPPOSITE[i]] => Side::Must,
            Some(_) => Side::Cant,
        }
    })
}

fn candidates(sides: [Side; 4]) -> impl Iterator<Item = u8> {
    PIECES.into_iter().filter(move |&p| {
        let open = opens(p);
        (0..4).all(|i| match sides[i] {
            Side::Must => open[i],
            Side::Cant => !open[i],
            Side::Unknown => true,
        })
    })
}

pub fn parse(input: &str) -> Grid {
    let lines: Vec<&str> = input.lines().collect();

    Grid {
        cells: lines.concat().into_bytes(),
        w: lines[0].len() as i32,
        h: lines.len() as i32,
    }
}

#[inline]
fn print_factor(pos: &(usize, usize)) -> usize {
    1 + pos.0 + 1000 * pos.1
}

#[inline]
fn print_times(b: u8) -> usize {
    match b {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        b'#' => 0,
        b'.' => 0,
        _ => unreachable!(),
    }
}

fn solve(grid: &Grid) -> Option<Grid> {
    let mut res = grid.clone();

    let mut q: VecDeque<(i32, i32)> = res
        .cells
        .iter()
        .enumerate()
        .filter(|&(_, &cell)| cell == b'.')
        .map(|(i, _)| res.pos(i))
        .collect();

    while let Some((r, c)) = q.pop_front() {
        let i = res.idx(r, c);
        if res.cells[i] != b'.' {
            // already solved
            continue;
        }

        let mut fits = candidates(sides(&res, r, c));
        let new = match (fits.next(), fits.next()) {
            (Some(piece), None) => piece,
            (None, _) => return None,
            _ => continue,
        };

        res.cells[i] = new;

        for (dr, dc) in DIRS {
            if get(&res, r + dr, c + dc) == Some(b'.') {
                q.push_back((r + dr, c + dc));
            }
        }
    }

    Some(res)
}

fn cost(grid: &Grid) -> usize {
    let mut cost = 0;

    for (i, &b) in grid.cells.iter().enumerate() {
        let (r, c) = grid.pos(i);
        cost += print_times(b) * print_factor(&(r as usize, c as usize));
    }

    cost
}

fn is_valid_circuit(grid: &Grid) -> bool {
    let total = grid
        .cells
        .iter()
        .filter(|&&b| b != b'.' && b != b'#')
        .count();

    let Some(first) = grid.cells.iter().position(|&cell| cell != b'#') else {
        return false;
    };

    let mut q: VecDeque<(i32, i32)> = VecDeque::from(vec![grid.pos(first)]);

    let mut seen = vec![false; grid.cells.len()];
    seen[first] = true;
    let mut reached = 1;

    while let Some((r, c)) = q.pop_front() {
        let here = opens(grid.cells[grid.idx(r, c)]);
        for (i, (dr, dc)) in DIRS.iter().enumerate() {
            let is_valid = match get(grid, r + dr, c + dc) {
                Some(b) if opens(b)[OPPOSITE[i]] && here[i] => true,
                _ => false,
            };

            if !is_valid {
                continue;
            }
            let next = grid.idx(r + dr, c + dc);
            if !seen[next] {
                seen[next] = true;
                reached += 1;
                q.push_back((r + dr, c + dc));
            }
        }
    }

    reached == total
}

fn has_early_loop(grid: &Grid) -> bool {
    let cells = grid.cells.iter().filter(|&&b| b != b'#').count();
    let mut seen = vec![false; grid.cells.len()];

    for (start, &b) in grid.cells.iter().enumerate() {
        if b == b'.' || b == b'#' || seen[start] {
            continue;
        }
        let (mut size, mut closed) = (0, true);
        let mut q = VecDeque::from([grid.pos(start)]);
        seen[start] = true;
        while let Some((r, c)) = q.pop_front() {
            size += 1;
            let here = opens(grid.cells[grid.idx(r, c)]);
            for (i, (dr, dc)) in DIRS.iter().enumerate() {
                if !here[i] {
                    continue;
                }
                match get(grid, r + dr, c + dc) {
                    Some(neigh) if opens(neigh)[OPPOSITE[i]] => {
                        let next = grid.idx(r + dr, c + dc);
                        if !seen[next] {
                            seen[next] = true;
                            q.push_back((r + dr, c + dc));
                        }
                    }
                    _ => closed = false,
                }
            }
        }
        if closed && size < cells {
            return true;
        }
    }
    false
}

pub fn part1(input: &Grid) -> usize {
    cost(&solve(input).expect("Part 1 is solveable"))
}

pub fn part2(input: &Grid) -> usize {
    let grid = solve(input).expect("Part 1 is solvable");

    let mut stack = vec![grid];

    while let Some(grid) = stack.pop() {
        let undecided = grid
            .cells
            .iter()
            .enumerate()
            .filter(|&(_, &cell)| cell == b'.')
            .map(|(i, _)| grid.pos(i));

        let Some((r, c)) = undecided.min_by_key(|&(r, c)| candidates(sides(&grid, r, c)).count())
        else {
            if is_valid_circuit(&grid) {
                return cost(&grid);
            }
            continue;
        };

        for p in candidates(sides(&grid, r, c)) {
            let mut next = grid.clone();
            let i = next.idx(r, c);
            next.cells[i] = p;
            if let Some(solved) = solve(&next) {
                if has_early_loop(&solved) {
                    continue;
                }
                stack.push(solved);
            }
        }
    }

    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day09.sample");
    const EXAMPLE2: &str = include_str!("../../../inputs/2026/day09.sample2");
    const INPUT: &str = include_str!("../../../inputs/2026/day09.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&mut parse(EXAMPLE)), 290521);
    }

    #[test]
    fn part1_example2() {
        assert_eq!(part1(&mut parse(EXAMPLE2)), 1853455);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&mut parse(INPUT)), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 662985);
    }

    #[test]
    fn part2_example2() {
        assert_eq!(part2(&parse(EXAMPLE2)), 2663193);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), 0);
    }
}
