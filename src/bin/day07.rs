use std::collections::HashMap;

use aoc_2026_rust::exec_time;

const INPUT: &str = include_str!("../../inputs/day07.txt");

enum Instruction<'a> {
    Coord(i64, i64),
    Midpoint(&'a str, &'a str),
    Offset(&'a str, i64, i64),
}

fn parse_input<'a>(input: &'a str) -> HashMap<&'a str, Instruction<'a>> {
    input
        .trim()
        .lines()
        .filter_map(|l| l.split_once(" is "))
        .map(|(id, rest)| {
            let instr = if let Some(coord) = rest.strip_prefix("at ") {
                let (x, y) = coord.split_once(",").unwrap();
                Instruction::Coord(x.parse().unwrap(), y.parse().unwrap())
            } else if let Some(midpoint) = rest.strip_prefix("between ") {
                let (a, b) = midpoint.split_once(" and ").unwrap();
                Instruction::Midpoint(a, b)
            } else {
                let (location, node) = rest.split_once(" from ").unwrap();
                let (x, y) = location.split_once(",").unwrap();
                Instruction::Offset(node, x.parse().unwrap(), y.parse().unwrap())
            };
            (id, instr)
        })
        .collect()
}

fn main() {
    let (result, duration) = exec_time!(part1(INPUT));
    println!("Part 1: {:?}", result);
    println!("Took: {:?}", duration);
    let (result, duration) = exec_time!(part2(INPUT));
    println!("Part 2: {:?}", result);
    println!("Took: {:?}", duration);
}

fn part1(input: &str) -> usize {
    0
}

fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
