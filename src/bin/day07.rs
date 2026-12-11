use std::collections::{HashMap, HashSet};

use aoc_2026_rust::exec_time;
use num::integer::{gcd, lcm};

const INPUT: &str = include_str!("../../inputs/day07.txt");

#[derive(Clone, Copy)]
enum Instruction<'a> {
    Coord(i64, i64),
    Midpoint(&'a str, &'a str),
    Offset(&'a str, i64, i64),
}

// original hashmap parse_input had me deadlocked until I realized the input
// has multiple keys with different equations -_-...
fn parse_lines<'a>(input: &'a str) -> Vec<(&'a str, Instruction<'a>)> {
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

fn parse_input<'a>(input: &'a str) -> HashMap<&'a str, Instruction<'a>> {
    parse_lines(input).into_iter().collect()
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

fn get_cols<'a>(instructions: &[(&'a str, Instruction<'a>)]) -> HashMap<&'a str, usize> {
    instructions
        .iter()
        .flat_map(|&(id, inst)| match inst {
            Instruction::Coord(_, _) => vec![id],
            Instruction::Offset(start, _, _) => vec![id, start],
            Instruction::Midpoint(a, b) => vec![id, a, b],
        })
        .collect::<HashSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(i, id)| (id, i))
        .collect()
}

fn build_matrix<'a>(
    instructions: &[(&'a str, Instruction<'a>)],
    cols: &HashMap<&'a str, usize>,
    is_x: bool,
) -> Vec<Vec<i128>> {
    let col_len = cols.len();
    instructions
        .iter()
        .map(|&(id, inst)| {
            // augmented matrix like HNF solution last year..
            // just no free vars or null space thankfully
            let mut row = vec![0_i128; col_len + 1];
            match inst {
                Instruction::Coord(x, y) => {
                    // 1 coefficient
                    row[cols[id]] = 1;
                    row[col_len] = if is_x { x.into() } else { y.into() };
                }
                Instruction::Offset(start, dx, dy) => {
                    row[cols[id]] = 1;
                    row[cols[start]] = -1;
                    row[col_len] = if is_x { dx.into() } else { dy.into() };
                }
                Instruction::Midpoint(a, b) => {
                    // 2 coefficients
                    row[cols[id]] = 2;
                    row[cols[a]] = -1;
                    row[cols[b]] = -1;
                    row[col_len] = 0;
                }
            }
            row
        })
        .collect()
}

fn rref(mat: &mut [Vec<i128>], target_col: usize) -> i128 {
    let mut rank = 0;
    let mut col = 0;
    let rhs_col = mat[0].len() - 1;
    let rows = mat.len();

    while rank < rows && col < rhs_col {
        if let Some(pivot) = (rank..rows)
            .filter(|&r| mat[r][col] != 0)
            .min_by_key(|&r| mat[r][col].abs())
        {
            mat.swap(rank, pivot);
            // integer reduction so keep it positive
            if mat[rank][col] < 0 {
                for c in 0..=rhs_col {
                    mat[rank][c] = -mat[rank][c];
                }
            }
            let pv = mat[rank][col];

            for r in 0..rows {
                if r == rank || mat[r][col] == 0 {
                    continue;
                };
                let coeff = mat[r][col];
                let l = lcm(coeff.abs(), pv);
                let m = l / coeff.abs();
                let n = (l / pv) * coeff.signum();
                for c in 0..=rhs_col {
                    mat[r][c] = m * mat[r][c] - n * mat[rank][c];
                }
                let mut g = 0_i128;
                for &v in &mat[r] {
                    g = gcd(g, v.abs());
                }
                if g > 1 {
                    for c in 0..=rhs_col {
                        mat[r][c] /= g;
                    }
                }
            }
            rank += 1;
            col += 1;
        } else {
            col += 1;
        }
    }
    for r in 0..rows {
        if mat[r][target_col] != 0 && (0..rhs_col).all(|c| c == target_col || mat[r][c] == 0) {
            return mat[r][rhs_col] / mat[r][target_col];
        }
    }
    unreachable!("So ugh..you done messed up")
}

fn main() {
    let (result, duration) = exec_time!(part1(INPUT));
    println!("Part 1: {:?}", result);
    println!("Took: {:?}", duration);
    let (result, duration) = exec_time!(part2(INPUT, "X"));
    println!("Part 2: {:?}", result);
    println!("Took: {:?}", duration);
}

fn part1(input: &str) -> String {
    let instructions = parse_input(input);
    let mut memo: HashMap<&str, (i64, i64)> = HashMap::new();
    let (x, y) = dfs("SHOVEL", &instructions, &mut memo);
    format!("{},{}", x, y)
}

fn part2(input: &str, start: &str) -> String {
    let instructions = parse_lines(input);
    let cols = get_cols(&instructions);
    // this isn't ideal..but it passed and I'm tired...
    let mut x_mat = build_matrix(&instructions, &cols, true);
    let mut y_mat = build_matrix(&instructions, &cols, false);
    let x = rref(&mut x_mat, cols[start]);
    let y = rref(&mut y_mat, cols[start]);
    format!("{},{}", x, y)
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

    const EXAMPLE_2: &str = "SHOVEL";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    fn test_part2() {
        // shovel: 874
        assert_eq!(part2(INPUT, EXAMPLE_2), "19379,10762");
    }
}
