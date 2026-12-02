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

// fn part2(input: &str) -> u64 {
//     0
// }

fn main() {
    let input = fs::read_to_string("input/day02.txt").expect("could not read input");
    println!("Part 1: {}\nPart 2:", part1(&input));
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

    // #[test]
    // fn example_part2() {
    //     assert_eq!(part2("roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv"), 0)
    // }
}
