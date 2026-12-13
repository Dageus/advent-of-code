use std::{
    cmp::Reverse,
    collections::{BinaryHeap, VecDeque},
};

const BASE: u8 = b'T';

const LEFT: usize = 2;
const RIGHT: usize = 3;

const OPPOSITE: [usize; 4] = [1, 0, 3, 2];

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// doors[from][to]
type Doors = [[Option<u64>; 4]; 4];

#[derive(Debug, Clone)]
struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<u8>>,
}

pub struct Schematic {
    rooms: Vec<Option<Room>>,
    ids: Vec<u8>,
    room_dim: usize,
}

pub fn parse(input: &str) -> Schematic {
    let mut rooms = vec![None; 128];
    let mut ids = Vec::new();

    for s in input.split("\n\n\n") {
        let sections: Vec<_> = s.split("\n\n").collect();

        let id = sections[0].split('"').nth(1).expect("Room name").as_bytes()[0];

        let grid = |s: &str| -> Vec<Vec<u8>> { s.lines().map(|l| l.as_bytes().to_vec()).collect() };
        let recursive = grid(sections[1]);
        let mundane = grid(sections[2]);

        rooms[id as usize] = Some(Room { recursive, mundane });
        ids.push(id);
    }

    let room_dim = rooms[BASE as usize]
        .as_ref()
        .expect("Room T")
        .recursive
        .len();

    Schematic {
        rooms,
        ids,
        room_dim,
    }
}

impl Schematic {
    fn room(&self, id: u8) -> &Room {
        self.rooms[id as usize].as_ref().expect("Room exists")
    }

    fn doors(&self) -> [(usize, usize); 4] {
        let n = self.room_dim;
        let m = n / 2;
        [(0, m), (n - 1, m), (m, 0), (m, n - 1)]
    }
}

fn get(grid: &[Vec<u8>], r: i32, c: i32) -> Option<u8> {
    if r < 0 || c < 0 || r >= grid.len() as i32 || c >= grid.len() as i32 {
        return None;
    }
    Some(grid[r as usize][c as usize]).filter(|&b| b != b'#')
}

fn bfs(grid: &[Vec<u8>], start: (usize, usize), doors: &[(usize, usize); 4]) -> [Option<u64>; 4] {
    let n = grid.len();
    let mut q = VecDeque::from([(start.0 as i32, start.1 as i32, 0u64)]);
    let mut seen = vec![vec![false; n]; n];
    seen[start.0][start.1] = true;

    let mut distances = [None; 4];

    while let Some((r, c, cost)) = q.pop_front() {
        if let Some(k) = doors.iter().position(|&d| d == (r as usize, c as usize)) {
            distances[k] = Some(cost);
        }

        for (dr, dc) in DIRS {
            let (nr, nc) = (r + dr, c + dc);
            if get(grid, nr, nc).is_some() && !seen[nr as usize][nc as usize] {
                seen[nr as usize][nc as usize] = true;
                q.push_back((nr, nc, cost + 1));
            }
        }
    }

    distances
}

fn room_distances(s: &Schematic) -> Vec<Doors> {
    let doors = s.doors();

    let mut tables = vec![[[None; 4]; 4]; 128];
    for &id in &s.ids {
        let mundane = &s.room(id).mundane;
        tables[id as usize] = doors.map(|d| bfs(mundane, d, &doors));
    }
    tables
}

fn bfs_weighted(
    grid: &[Vec<u8>],
    prev: &[Doors],
    doors: &[(usize, usize); 4],
    from: usize,
) -> [Option<u64>; 4] {
    let n = grid.len();
    let (sr, sc) = doors[from];

    let mut heap = BinaryHeap::from([(Reverse(0u64), sr, sc, from)]);
    let mut seen = vec![[false; 4]; n * n];
    let mut distances = [None; 4];

    while let Some((Reverse(cost), r, c, d)) = heap.pop() {
        if seen[r * n + c][d] {
            continue;
        }
        seen[r * n + c][d] = true;

        if doors[d] == (r, c) {
            distances[d] = Some(cost);
        }

        let child = grid[r][c];
        for e in 0..4 {
            if let Some(k) = prev[child as usize][d][e] {
                heap.push((Reverse(cost + k), r, c, e));
            }
        }

        let (dr, dc) = DIRS[d];
        let nr = r.checked_add_signed(dr as isize);
        let nc = c.checked_add_signed(dc as isize);
        if let (Some(nr), Some(nc)) = (nr, nc) {
            if nr < n && nc < n {
                heap.push((Reverse(cost + 1), nr, nc, OPPOSITE[d]));
            }
        }
    }

    distances
}

fn level_up(s: &Schematic, prev: &[Doors]) -> Vec<Doors> {
    let doors = s.doors();

    let mut tables = vec![[[None; 4]; 4]; 128];
    for &id in &s.ids {
        let recursive = &s.room(id).recursive;
        tables[id as usize] =
            std::array::from_fn(|from| bfs_weighted(recursive, prev, &doors, from));
    }
    tables
}

fn solve(s: &Schematic, expansions: u32) -> u64 {
    let mut tables = room_distances(s);

    for _ in 0..=expansions {
        tables = level_up(s, &tables);
    }

    tables[BASE as usize][LEFT][RIGHT].expect("Path exists")
}

pub fn part1(s: &Schematic) -> u64 {
    solve(s, 8)
}

pub fn part2(s: &Schematic) -> u64 {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day12.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day12.input");

    #[test]
    fn small_examples() {
        let s = parse(EXAMPLE);
        assert_eq!(solve(&s, 0), 40);
        assert_eq!(solve(&s, 1), 222);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 19472200);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), 0);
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
