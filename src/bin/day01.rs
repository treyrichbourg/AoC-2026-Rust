use std::collections::{HashMap, HashSet};

use itertools::sorted;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for i in input.lines().filter_map(|l| l.trim().parse::<usize>().ok()) {
        *counts.entry(i).or_insert(0) += 1;
    }

    let mut sorted: Vec<(usize, usize)> = counts.into_iter().collect();
    sorted.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    sorted
        .into_iter()
        .take(3)
        .map(|(num, _count)| num)
        .product()
}

fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
