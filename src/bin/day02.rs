use std::fs;
use std::iter;

/// The waypoints in the order they repeat. The robot starts on red.
const COLORS: &[u8] = b"roygbv";

/// Maps a program character to its position on the wheel.
fn position(color: u8) -> usize {
    COLORS
        .iter()
        .position(|&c| c == color)
        .unwrap_or_else(|| panic!("invalid color: {:?}", char::from(color)))
}

fn parse(input: &str) -> Vec<usize> {
    input.trim().bytes().map(position).collect()
}

/// Distance to the next waypoint of color `to`, starting from one of color
/// `from`. The *next* waypoint is never the one you are on, so the same color
/// is a full lap (6), not 0.
fn steps_between(from: usize, to: usize) -> u64 {
    ((to + COLORS.len() - from - 1) % COLORS.len() + 1) as u64
}

/// Total distance traveled following `program`, starting at red.
fn total_distance(program: &[usize]) -> u64 {
    iter::once(0)
        .chain(program.iter().copied())
        .zip(program.iter().copied())
        .map(|(from, to)| steps_between(from, to))
        .sum()
}

fn part1(input: &str) -> u64 {
    total_distance(&parse(input))
}

/// The Elves' trick: always take the farthest instruction available. Walking
/// that rule from red always visits colors in reverse wheel order (r, v, b, g,
/// y, o), using up every copy of a color before moving on. So the best
/// rearrangement is just the program sorted in that order.
fn part2(input: &str) -> u64 {
    let mut program = parse(input);
    program.sort_unstable_by_key(|&p| (COLORS.len() - p) % COLORS.len());
    total_distance(&program)
}

fn main() {
    let input = fs::read_to_string("input/day02.txt").expect("could not read input");
    println!("Part 1: {}\nPart 2: {}", part1(&input), part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn rearranged_program_matches_puzzle() {
        // The puzzle rearranges `rybryb` into `rrbbyy`.
        assert_eq!(part1("rrbbyy"), 32);
    }
}
