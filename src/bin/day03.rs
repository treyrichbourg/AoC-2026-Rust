use itertools::Itertools;

const INPUT: &str = include_str!("../../inputs/day03.txt");

fn is_tree(t: u8) -> bool {
    match t {
        b'.' => false,
        b'#' => true,
        _ => panic!("Ahhhhh"),
    }
}

fn parse_trees(input: &str) -> Vec<(usize, usize)> {
    input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.bytes()
                .enumerate()
                .filter_map(move |(c, b)| is_tree(b).then_some((r, c)))
        })
        .collect()
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    let tree_tracka = parse_trees(input);
    tree_tracka
        .iter()
        .array_combinations()
        .filter(|&[&(r1, c1), &(r2, c2)]| {
            if r1 != r2 {
                return false;
            }
            let dist = c2 - c1;
            tree_tracka.binary_search(&(r1 + dist, c1)).is_ok()
                && tree_tracka.binary_search(&(r1 + dist, c2)).is_ok()
        })
        .count()
}

fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";
    const EXAMPLE_2: &str = "\
#####
#####
#####
#####
#####";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
        assert_eq!(part1(EXAMPLE_2), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
