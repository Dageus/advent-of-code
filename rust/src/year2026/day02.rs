#[inline]
fn to_index(b: u8) -> usize {
    match b {
        b'r' => 6,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[inline]
fn distance(from: usize, to: usize) -> usize {
    if to > from { to - from } else { 6 + to - from }
}

pub fn parse(input: &str) -> Vec<usize> {
    input.trim().bytes().map(to_index).collect()
}

pub fn part1(input: &[usize]) -> usize {
    let init = distance(0, input[0]);

    input
        .array_windows()
        .fold(init, |total, &[from, to]| total + distance(from, to))
}

pub fn part2(input: &[usize]) -> usize {
    let mut sorted = input.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    part1(&sorted)

    // optimized approach
    //
    // let leftover = 6 - input.iter().min().unwrap();
    // 6 * input.len() - leftover
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_01_EXAMPLE_01: &str = include_str!("../../../inputs/2026/day02.p1-1.sample");
    const PART_01_EXAMPLE_02: &str = include_str!("../../../inputs/2026/day02.p1-2.sample");
    const PART_01_EXAMPLE_03: &str = include_str!("../../../inputs/2026/day02.p1-3.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day02.input");
    const PART_02_EXAMPLE_01: &str = include_str!("../../../inputs/2026/day02.p2-1.sample");
    const PART_02_EXAMPLE_02: &str = include_str!("../../../inputs/2026/day02.p2-2.sample");
    const PART_02_EXAMPLE_03: &str = include_str!("../../../inputs/2026/day02.p2-3.sample");

    #[test]
    fn part1_example01() {
        assert_eq!(part1(&parse(PART_01_EXAMPLE_01)), 11);
    }

    #[test]
    fn part1_example02() {
        assert_eq!(part1(&parse(PART_01_EXAMPLE_02)), 30);
    }

    #[test]
    fn part1_example03() {
        assert_eq!(part1(&parse(PART_01_EXAMPLE_03)), 35);
    }

    #[test]
    #[ignore = "replace 0 with the accepted answer"]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), 0);
    }

    #[test]
    fn part2_example01() {
        assert_eq!(part2(&parse(PART_02_EXAMPLE_01)), 33);
    }

    #[test]
    fn part2_example02() {
        assert_eq!(part2(&parse(PART_02_EXAMPLE_02)), 55);
    }

    #[test]
    fn part2_example03() {
        assert_eq!(part2(&parse(PART_02_EXAMPLE_03)), 103);
    }

    #[test]
    #[ignore = "replace 0 with the accepted answer"]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), 0);
    }
}
