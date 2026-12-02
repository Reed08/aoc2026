use std::collections::HashMap;
use std::fs;

/// Returns `(id, count)` pairs sorted from least to most common.
/// Ties are broken by id so the order is deterministic.
fn get_freqs(input: &str) -> Vec<(u16, u64)> {
    let mut freq: HashMap<u16, u64> = HashMap::new();

    for id in input.lines().filter_map(|line| line.trim().parse().ok()) {
        *freq.entry(id).or_default() += 1;
    }

    let mut sorted: Vec<_> = freq.into_iter().collect();
    sorted.sort_unstable_by_key(|&(id, count)| (count, id));
    sorted
}

fn product_of_ids<'a>(entries: impl Iterator<Item = &'a (u16, u64)>) -> u64 {
    entries.take(3).map(|&(id, _)| u64::from(id)).product()
}

fn part1(freqs: &[(u16, u64)]) -> u64 {
    product_of_ids(freqs.iter().rev())
}

fn part2(freqs: &[(u16, u64)]) -> u64 {
    product_of_ids(freqs.iter())
}

fn main() {
    let input = fs::read_to_string("input/day01.txt").expect("could not read input");
    let freqs = get_freqs(&input);
    println!("Part 1: {}\nPart 2: {}", part1(&freqs), part2(&freqs));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
    57
    55
    57
    76
    78
    57
    45
    43
    78
    43
    76
    43
    78
    57
    45
    57
    76
    43
    43
    76";

    #[test]
    fn example_part1() {
        assert_eq!(part1(&get_freqs(EXAMPLE)), 186276);
    }

    #[test]
    fn example_part2() {
        assert_eq!(part2(&get_freqs(EXAMPLE)), 193050);
    }
}
