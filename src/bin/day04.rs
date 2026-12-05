const INPUT: &str = include_str!("../../inputs/day04.txt");

fn min_instructions(barcode: &[u8]) -> usize {
    let len = barcode.len();
    (1..len)
        .find(|&candidate| {
            (0..candidate).all(|offset| {
                let mut col = barcode[offset..]
                    .iter()
                    .step_by(candidate)
                    .filter(|&&b| b != b'?');
                col.next().is_none_or(|&first| col.all(|&b| b == first))
            })
        })
        .unwrap_or(len)
}

fn main() {
    println!("Part 1: {}", part1(INPUT));
    println!("Part 2: {}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .lines()
        .map(|l| min_instructions(&l.as_bytes()))
        .sum()
}

fn part2(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 0);
    }
}
