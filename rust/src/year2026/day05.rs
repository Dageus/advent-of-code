use std::collections::{HashSet, VecDeque};

pub fn parse(input: &str) -> Vec<&str> {
    input.split_whitespace().collect()
}

fn compute(command: &str, mut accumulator: i32) -> i32 {
    let action = &command[1..command.len() - 1];
    match action.as_bytes()[0] {
        b'*' => accumulator *= action[1..].parse::<i32>().unwrap(),
        b'/' => accumulator /= action[1..].parse::<i32>().unwrap(),
        b'o' => accumulator = format!("{:o}", accumulator).parse::<i32>().unwrap(),
        b'b' => accumulator /= 10,
        _ => {
            if action.contains('-') {
                let (old, new) = action.split_once("->").unwrap();
                let mut s = accumulator.to_string();
                s = s.replace(old, new);
                accumulator = s.parse::<i32>().unwrap();
            } else {
                accumulator = accumulator * 10 + action.parse::<i32>().unwrap();
            }
        }
    }

    accumulator
}

pub fn part1(commands: &[&str]) -> i32 {
    let mut sum = 0;
    let n = commands.len();

    let mut seen: HashSet<i32> = HashSet::new();

    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                let mut num = 0;
                num = compute(commands[i], num);
                num = compute(commands[j], num);
                num = compute(commands[k], num);
                if seen.insert(num) {
                    sum += num;
                }
            }
        }
    }

    sum
}

pub fn part2(commands: &[&str]) -> i32 {
    let mut sum = 0;

    let mut seen: HashSet<i32> = HashSet::new();
    seen.insert(0);

    let mut queue: VecDeque<i32> = VecDeque::new();
    queue.push_back(0);
    while let Some(curr) = queue.pop_front() {
        for &c in commands {
            let res = compute(c, curr);
            if seen.insert(res) && (res < 10000) {
                sum += res;
                queue.push_back(res);
            }
        }
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../../inputs/2026/day05.sample");
    const INPUT: &str = include_str!("../../../inputs/2026/day05.input");

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 4268);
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
