use std::collections::{HashMap, HashSet, VecDeque};

use aoc_2026_rust::exec_time;

const INPUT: &str = include_str!("../../inputs/day06.txt");

fn bfs_again(lights: &HashMap<usize, HashSet<usize>>) -> usize {
    let (mut queue, mut visited): (VecDeque<usize>, HashSet<usize>) = lights
        .iter()
        .filter(|(_, n)| n.len() < 4)
        .map(|(&id, _)| (id, id))
        .unzip();

    let mut center = 0;
    while let Some(id) = queue.pop_front() {
        for &n in lights.get(&id).unwrap() {
            if visited.insert(n) {
                queue.push_back(n);
                center = n
            }
        }
    }
    center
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
    let mut lights: HashMap<usize, HashSet<usize>> = HashMap::new();
    input
        .trim()
        .lines()
        .filter_map(|l| l.split_once('-'))
        .for_each(|(id, neighbors)| {
            let id: usize = id.parse().unwrap();
            neighbors.split(',').for_each(|n| {
                let n: usize = n.parse().unwrap();
                lights.entry(id).or_default().insert(n);
                lights.entry(n).or_default().insert(id);
            })
        });
    bfs_again(&lights)
}

fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
