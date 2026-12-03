use std::collections::HashMap;

pub fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.trim().parse().unwrap()).collect()
}

pub fn part1(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for &i in input {
        *counts.entry(i).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();

    pairs.sort_unstable_by_key(|&(_, count)| count);

    pairs
        .iter()
        .rev()
        .take(3)
        .map(|&(value, _)| value)
        .product()
}

pub fn part2(input: &[i64]) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for &i in input {
        *counts.entry(i).or_insert(0) += 1;
    }

    let mut pairs: Vec<_> = counts.into_iter().collect();

    pairs.sort_unstable_by_key(|&(_, count)| count);

    pairs
        .iter()
        .take(3)
        .map(|&(value, _)| value)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day01.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day01.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    #[ignore = "replace 0 with the accepted answer"]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }

    #[test]
    #[ignore = "replace 0 with the accepted answer"]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), 0);
    }
}
