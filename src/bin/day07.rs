use std::collections::HashMap;

use aoc_2026_rust::exec_time;

const INPUT: &str = include_str!("../../inputs/day07.txt");

#[derive(Clone, Copy)]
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

fn dfs<'a>(
    curr: &'a str,
    instructions: &HashMap<&'a str, Instruction<'a>>,
    memo: &mut HashMap<&'a str, (i64, i64)>,
) -> (i64, i64) {
    if let Some(&coords) = memo.get(&curr) {
        return coords;
    }

    let coords = match instructions[curr] {
        Instruction::Coord(x, y) => (x, y),
        Instruction::Offset(start, dx, dy) => {
            let (x, y) = dfs(start, instructions, memo);
            (x + dx, y + dy)
        }
        Instruction::Midpoint(a, b) => {
            let (x1, y1) = dfs(a, instructions, memo);
            let (x2, y2) = dfs(b, instructions, memo);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    };

    memo.insert(curr, coords);
    coords
}

fn main() {
    let (result, duration) = exec_time!(part1(INPUT));
    println!("Part 1: {:?}", result);
    println!("Took: {:?}", duration);
    let (result, duration) = exec_time!(part2(INPUT));
    println!("Part 2: {:?}", result);
    println!("Took: {:?}", duration);
}

fn part1(input: &str) -> (i64, i64) {
    let instructions = parse_input(input);
    let mut memo: HashMap<&str, (i64, i64)> = HashMap::new();
    dfs("SHOVEL", &instructions, &mut memo)
}

fn part2(input: &str) -> usize {
    // dfs immediately failed with my part1 solver..
    // So now iterative dfs walk from starting point with some
    // loggy boys to figure this out..
    let instructions = parse_input(input);
    let mut stack = vec!["X"];
    let mut seen = std::collections::HashSet::new();

    while let Some(curr) = stack.pop() {
        if !seen.insert(curr) {
            continue;
        }
        match instructions.get(curr) {
            None => println!("missing: {}", curr),
            Some(Instruction::Coord(x, y)) => println!("coord {}: ({}, {})", curr, x, y),
            Some(Instruction::Offset(a, _, _)) => stack.push(a),
            Some(Instruction::Midpoint(a, b)) => {
                stack.push(a);
                stack.push(b);
            }
        }
    }
    println!("total reachable from X: {}", seen.len());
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
        assert_eq!(part1(EXAMPLE), (10185, 13797));
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
