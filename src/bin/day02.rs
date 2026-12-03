const INPUT: &str = include_str!("../../inputs/day02.txt");

fn color_index(b: u8) -> i32 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Ahhhhh"),
    }
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .bytes()
        .map(color_index)
        .fold((0, 0_usize), |(prev, total), curr| {
            let diff = curr - prev;
            let step = if diff <= 0 { diff + 6 } else { diff };
            (curr, total + step as usize)
        })
        .1
}

fn part2(input: &str) -> usize {
    let terry_reverse = |b| match b {
        b'r' => 0,
        b'o' => 5,
        b'y' => 4,
        b'g' => 3,
        b'b' => 2,
        b'v' => 1,
        _ => 0,
    };

    let max_offset = input.trim().bytes().map(terry_reverse).max().unwrap_or(0);

    input.trim().len() * 6 - max_offset
}

#[cfg(test)]
mod tests {
    use super::*;

    // part 1
    const EXAMPLE: &str = "obbvb";
    const EXAMPLE_2: &str = "roygbv";
    const EXAMPLE_3: &str = "vbgyor";
    const EXAMPLE_4: &str = "vvvvvv";

    //part 2
    const EXAMPLE_5: &str = "rybryb";
    const EXAMPLE_6: &str = "vrvbvg";
    const EXAMPLE_7: &str = "groovyyoyo";
    const EXAMPLE_8: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 16);
        assert_eq!(part1(EXAMPLE_2), 11);
        assert_eq!(part1(EXAMPLE_3), 30);
        assert_eq!(part1(EXAMPLE_4), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE_5), 32);
        assert_eq!(part2(EXAMPLE_6), 33);
        assert_eq!(part2(EXAMPLE_7), 55);
        assert_eq!(part2(EXAMPLE_8), 103);
    }
}
