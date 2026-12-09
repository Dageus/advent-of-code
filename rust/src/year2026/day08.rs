pub fn parse(input: &str) -> (String, String) {
    let base: u64 = 100_000_000_000_000;

    let lines: Vec<&str> = input
        .lines()
        .map(|x| x.split_once(":").unwrap().1.trim())
        .collect();

    let seed = lines[0].to_string();
    let start = lines[1].parse::<u64>().unwrap();
    let passwd_len = lines[2].parse::<u64>().unwrap();

    (
        passwd_at(&seed, start, passwd_len),
        passwd_at(&seed, start + base, passwd_len),
    )
}

fn passwd_at(seed: &String, mut passwd_start: u64, len: u64) -> String {
    let seed_len = seed.len() as u64;
    let get_k = |n: u64| (u64::isqrt(1 + 8 * n) - 1) / 2;

    let start = |n| seed_len + (n * (n + 1)) / 2;

    let original_idx = |n, idx| (2 * n) - (idx - start(n));

    // ====

    let mut res = String::new();

    let mut idx_k;

    while res.len() < len as usize {
        idx_k = passwd_start - 1;
        while idx_k >= seed_len {
            idx_k = original_idx(get_k(idx_k - seed_len), idx_k);
        }
        res.push(seed.as_bytes()[idx_k as usize] as char);
        passwd_start += 1;
    }

    res
}

pub fn part1(res: &(String, String)) -> String {
    res.0.clone()
}

pub fn part2(res: &(String, String)) -> String {
    res.1.clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day08.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day08.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "dceacbed");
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
