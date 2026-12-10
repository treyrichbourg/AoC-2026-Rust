use std::collections::{HashMap, HashSet, VecDeque};

use aoc_2026_rust::exec_time;

const INPUT: &str = include_str!("../../inputs/day06.txt");

fn get_lights(input: &str) -> HashMap<usize, HashSet<usize>> {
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
    lights
}

fn find_center(lights: &HashMap<usize, HashSet<usize>>) -> usize {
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

fn build_grid(lights: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, (isize, isize)> {
    let (&corner, neighbors) = lights.iter().find(|(_, n)| n.len() == 2).unwrap();

    let mut queue = VecDeque::new();
    let mut visited = HashSet::from([corner]);
    let mut grid = HashMap::from([(corner, (0, 0))]);

    for (i, &id) in neighbors.iter().enumerate() {
        let (r, c) = if i == 0 { (1, 0) } else { (0, 1) };
        visited.insert(id);
        grid.insert(id, (r, c));
        queue.push_back((id, r, c));
    }

    while let Some((id, r, c)) = queue.pop_front() {
        for &n in &lights[&id] {
            if visited.contains(&n) {
                continue;
            }

            // fill the first 2 edges that touch (top/left) and then fill
            // the rest of the grid with a standard (r-1,c) & (r,c-1)
            if lights[&id].len() == 3 && lights[&n].len() <= 3 && (r == 0 || c == 0) {
                let (nr, nc) = if c == 0 { (r + 1, 0) } else { (0, c + 1) };
                visited.insert(n);
                grid.insert(n, (nr, nc));
                queue.push_back((n, nr, nc));
            } else {
                for &adj in &lights[&n] {
                    if adj != id
                        && let Some(&(r2, c2)) = grid.get(&adj)
                    {
                        let (nr, nc) = (r.max(r2), c.max(c2));
                        visited.insert(n);
                        grid.insert(n, (nr, nc));
                        queue.push_back((n, nr, nc));
                        break;
                    }
                }
            }
        }
    }
    grid
}

fn transform_coord((r, c): (isize, isize), swap: bool, dr: isize, dc: isize) -> (isize, isize) {
    let (r, c) = (r * dr, c * dc);
    if swap { (c, r) } else { (r, c) }
}

fn main() {
    let (result, duration) = exec_time!(part1(INPUT));
    println!("Part 1: {:?}", result);
    println!("Took: {:?}", duration);
    let anchors = HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    let (result, duration) = exec_time!(part2(INPUT, anchors, 2026));
    println!("Part 2: {:?}", result);
    println!("Took: {:?}", duration);
}

fn part1(input: &str) -> usize {
    find_center(&get_lights(input))
}

fn part2(input: &str, anchors: HashMap<usize, (isize, isize)>, target: usize) -> String {
    let grid = build_grid(&get_lights(input));
    let (&first, &(fr, fc)) = anchors.iter().next().unwrap();
    // this could be done with iterator/swap/itertools but my smooth brain
    // is having issues reading so we going old school.
    for swap in [false, true] {
        for dr in [-1, 1] {
            for dc in [-1, 1] {
                let (tr, tc) = transform_coord(grid[&first], swap, dr, dc);
                let (or, oc) = (fr - tr, fc - tc);

                let all_match = anchors.iter().all(|(id, (nr, nc))| {
                    let (tr, tc) = transform_coord(grid[&id], swap, dr, dc);
                    (tr + or, tc + oc) == (*nr, *nc)
                });

                if all_match {
                    let (rr, rc) = transform_coord(grid[&target], swap, dr, dc);
                    return format!("{},{}", rr + or, rc + oc);
                }
            }
        }
    }
    panic!("Couldn't solve, big sad");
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
        let anchors = HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
        assert_eq!(part2(EXAMPLE, anchors, 7), "12,22");
    }
}
