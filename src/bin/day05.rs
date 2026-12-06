use std::collections::{HashSet, VecDeque};

use aoc_2026_rust::exec_time;

const INPUT: &str = include_str!("../../inputs/day05.txt");

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(s: &str) -> Button {
        let b = s.trim_start_matches("[").trim_end_matches("]");
        if b == "oct" {
            Button::Oct
        } else if b == "bksp" {
            Button::Bksp
        } else if let Some(rest) = b.strip_prefix("*") {
            Button::Multiply(rest.parse().unwrap())
        } else if let Some(rest) = b.strip_prefix("/") {
            Button::Divide(rest.parse().unwrap())
        } else if let Some((old, new)) = b.split_once("->") {
            Button::Replace(old.to_string(), new.to_string())
        } else {
            Button::Append(b.parse().unwrap())
        }
    }

    fn press(&self, n: usize) -> usize {
        match self {
            Button::Append(val) => format!("{n}{val}").parse().unwrap_or(0),
            Button::Multiply(val) => n * val,
            Button::Divide(val) => n / val,
            Button::Replace(old, new) => n.to_string().replace(old, new).parse().unwrap_or(0),
            Button::Oct => format!("{:o}", n).parse().unwrap(),
            Button::Bksp => n / 10,
        }
    }
}

fn bfs_dis_bish(buttons: &[Button], limit: Option<usize>) -> usize {
    let mut queue = VecDeque::from([(0, 0)]);
    let mut visited = HashSet::from([0]);
    let limit = limit.unwrap_or(usize::MAX);

    while let Some((val, presses)) = queue.pop_front() {
        if limit == 3 && presses == 3 {
            continue;
        };
        for button in buttons {
            let next = button.press(val);
            if limit == 4 && next > 9999 {
                continue;
            }
            if visited.insert(next) {
                queue.push_back((next, presses + 1));
            }
        }
    }
    visited.iter().sum()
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
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    bfs_dis_bish(&buttons, Some(3))
}

fn part2(input: &str) -> usize {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    bfs_dis_bish(&buttons, Some(4))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
