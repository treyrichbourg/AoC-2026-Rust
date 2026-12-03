use itertools::Itertools;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    input
        .lines()
        .filter_map(|l| l.trim().parse::<usize>().ok())
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(num, _)| num)
        .product()
}

fn part2(input: &str) -> usize {
    input
        .lines()
        .filter_map(|l| l.trim().parse::<usize>().ok())
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(num, _)| num)
        .product()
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
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
