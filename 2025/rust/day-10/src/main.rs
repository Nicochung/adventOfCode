use std::{cmp::min, usize};

use itertools::Itertools;

fn main() {
    let input1 = include_str!("input1.txt");
    println!("{}", part1(input1));

    let input2 = include_str!("input2.txt");
    println!("{}", part2(input2));
}

fn buttons_to_number(v: &String) -> usize {
    v.split(",").fold(0, |acc: usize, v| {
        let idx = v.parse::<usize>().unwrap();
        acc ^ (1 << idx)
    })
}

fn part1(input: &str) -> String {
    let presses = input
        .lines()
        .map(|v| {
            let splited_vec = v
                .replace(&['[', ']', '(', ')', '{', '}'][..], "")
                .split_whitespace()
                .map(|v| v.to_string())
                .collect::<Vec<String>>();
            // Convert light to number for easier xor '.##.' -> 0110 -> 6
            // Note that the order of light and number is reversed
            let light = &splited_vec[0]
                .chars()
                .enumerate()
                .fold(
                    0,
                    |acc: usize, (idx, char)| if char == '#' { acc ^ (1 << idx) } else { acc },
                );
            // Convert buttons to number for easier xor '3' -> 1000 -> 8
            let buttons = &splited_vec[1..splited_vec.len() - 1]
                .iter()
                .map(buttons_to_number)
                .collect::<Vec<usize>>();

            let _joltage = &splited_vec[splited_vec.len() - 1];
            // Brute force with backtracking try all combination to get minimum
            let mut min_presses = usize::MAX;

            for i in 1..=buttons.len() {
                let _ = buttons.iter().combinations(i).for_each(|combin| {
                    let mut res = 0;
                    let len = combin.len();
                    for button in combin {
                        res = res ^ button;
                    }
                    // if found valid solutions
                    if res == *light {
                        min_presses = min(len, min_presses);
                    }
                });

                // println!("{:?}", it);
            }

            // println!("{:?} {:?} {:?}", light, buttons, min_presses);
            min_presses
        })
        .collect::<Vec<usize>>();

    format!("{}", presses.iter().sum::<usize>())
}

fn part2(input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn idx_to_usize_number() {
        // 3 -> 1000 -> 8
        assert_eq!(buttons_to_number(&"3".to_string()), 8);
        // "0,2,3,4" -> 11101 -> 28
        assert_eq!(buttons_to_number(&"0,2,3,4".to_string()), 29);
        // "0,1,2,4,5" -> 110111 -> 28
        assert_eq!(buttons_to_number(&"0,1,2,4,5".to_string()), 55);
    }

    #[test]
    fn part1_example() {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(part1(input), "7");
    }

    #[test]
    fn part2_example() {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
        assert_eq!(part2(input), "33");
    }
}
