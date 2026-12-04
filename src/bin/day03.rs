use itertools::Itertools;

const INPUT: &str = include_str!("../../inputs/day03.txt");

fn is_tree(t: u8) -> bool {
    match t {
        b'.' => false,
        b'#' => true,
        _ => panic!("Ahhhhh"),
    }
}

fn parse_trees(input: &str) -> Vec<(isize, isize)> {
    input
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.bytes()
                .enumerate()
                .filter_map(move |(c, b)| is_tree(b).then_some((r as isize, c as isize)))
        })
        .collect()
}

fn distance(c1: (isize, isize), c2: (isize, isize)) -> (isize, isize) {
    ((c2.0 - c1.0), (c2.1 - c1.1))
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
    let tree_tracka = parse_trees(input);
    tree_tracka
        .iter()
        .array_combinations()
        .filter(|&[&c1, &c2]| {
            let (dr, dc) = distance(c1, c2);
            tree_tracka.binary_search(&(c1.0 + dc, c1.1 - dr)).is_ok()
                && tree_tracka.binary_search(&(c2.0 + dc, c2.1 - dr)).is_ok()
        })
        .count()
        / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    // part 1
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

    // part 2
    const EXAMPLE_3: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#";
    const EXAMPLE_4: &str = "\
#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 5);
        assert_eq!(part1(EXAMPLE_2), 30);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE_3), 5);
        assert_eq!(part2(EXAMPLE_4), 196);
    }
}
