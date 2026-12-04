pub fn parse(input: &str) -> &str {
    input
}

fn minimum_instructions(barcode: &str) -> u64 {
    let bytes = barcode.as_bytes();
    let n = bytes.len();
    let mut inst = 0u64;

    for i in 1..=n {
        let mut candidates = vec![b'?'; i];
        let mut failed = false;

        for (j, &curr) in bytes.iter().enumerate() {
            let idx = j % i;
            if candidates[idx] == b'?' {
                candidates[idx] = curr;
            }
            if candidates[idx] == curr || curr == b'?' {
                continue;
            } else {
                failed = true;
                break;
            }
        }

        if !failed {
            inst += i as u64;
            break;
        }
    }

    inst
}

pub fn part1(input: &str) -> u64 {
    let lines = input.lines();
    let mut sum = 0u64;

    for l in lines {
        sum += minimum_instructions(l)
    }

    sum
}

pub fn part2(input: &str) -> u64 {
    let barcode: String = input.lines().collect();

    minimum_instructions(barcode.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day04.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day04.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 16);
    }

    #[test]
    fn part1_input() {
        assert_eq!(part1(&parse(INPUT)), 8101);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 16);
    }

    #[test]
    fn part2_input() {
        assert_eq!(part2(&parse(INPUT)), 1628);
    }
}
