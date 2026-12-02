use std::fs;

fn part1(input: &str) -> u64 {
    let mut rainbow = [b'o', b'y', b'g', b'b', b'v', b'r'].into_iter().cycle();

    let mut in_bytes = input.trim().bytes();
    let mut current_color: u8;
    let mut steps: u64 = 0;

    while let Some(target) = in_bytes.next() {
        loop {
            current_color = rainbow.next().unwrap();
            steps += 1;

            if current_color == target {
                break;
            }
        }
    }

    steps
}

fn part2(input: &str) -> u64 {
    let mut rainbow = [b'r', b'o', b'y', b'g', b'b', b'v'].into_iter().cycle();
    let mut available_instructions: Vec<u8> = input.trim().bytes().collect();
    let mut steps: u64 = 0;
    let mut current_loc = b'r';

    while available_instructions.len() > 0 {
        let mut temp_steps: u8 = 0;
        let mut best: u8 = 0;
        let mut best_steps: u8 = 0;
        let mut temp_loc: u8 = rainbow.next().unwrap();
        while temp_loc != current_loc {
            temp_loc = rainbow.next().unwrap();
        }
        loop {
            temp_loc = rainbow.next().unwrap();
            temp_steps += 1;
            if available_instructions.contains(&temp_loc) {
                best = temp_loc;
                best_steps = temp_steps;
            }

            if temp_loc == current_loc {
                break;
            }
        }
        current_loc = available_instructions.remove(
            available_instructions
                .iter()
                .position(|x| *x == best)
                .unwrap(),
        );
        // println!("Choosing {}", char::from(best));
        steps += u64::from(best_steps);
    }

    steps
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
}
