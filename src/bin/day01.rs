use std::collections::HashMap;
use std::fs;

fn get_freqs(input: &str) -> Vec<(u16, u64)> {
    let mut freq: HashMap<u16, u64> = HashMap::new();

    for line in input.lines() {
        let line = line.trim();

        let Ok(id) = line.parse::<u16>() else {
            continue;
        };

        *freq.entry(id).or_insert(0) += 1;
    }

    let mut sorted = freq.into_iter().collect::<Vec<(u16, u64)>>();

    sorted.sort_by_key(|x| x.1);

    sorted
}

fn part1(freqs: &Vec<(u16, u64)>) -> u64 {
    freqs[freqs.len().saturating_sub(3)..]
        .iter()
        .fold(1, |acc, e| acc * e.0 as u64)
}

fn part2(freqs: &Vec<(u16, u64)>) -> u64 {
    freqs[0..3].iter().fold(1, |acc, e| acc * e.0 as u64)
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
        let freqs = get_freqs(&EXAMPLE);
        assert_eq!(part1(&freqs), 186276);
    }

    #[test]
    fn example_part2() {
        let freqs = get_freqs(&EXAMPLE);
        assert_eq!(part2(&freqs), 193050)
    }
}
