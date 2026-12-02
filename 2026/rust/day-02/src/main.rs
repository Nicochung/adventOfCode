use core::panic;
#[cfg(test)]
use std::println;
use std::{collections::HashMap, todo};

const INSTRUCTIONS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let input1 = include_str!("input1.txt");
    let input2 = include_str!("input2.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

fn part1(input: &str) -> i32 {
    let mut total_distance = 0;
    let mut current_pos = 0;

    for color in input.chars() {
        let target_pos = match color {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid Input"),
        };
        // Robot will always go to the next waypoint
        // Always move to the right
        let distance_diff = target_pos - current_pos;

        let moved_by = match distance_diff {
            // Move right, no need to wrap
            1.. => distance_diff,
            // Move whole length
            0 => 6,
            // Move right, with wrap
            _ => distance_diff + 6,
        };
        #[cfg(test)]
        println!("diff:{:?} - moved_by:{:?}", distance_diff, moved_by);
        current_pos = (current_pos + moved_by) % 6;

        total_distance += moved_by;
    }

    total_distance
}

fn get_next_best_option(cur: i32, n: i32) -> usize {
    ((cur + (6 - n)) % 6) as usize
}

fn part2(input: &str) -> i32 {
    let mut total_distance = 0;
    let mut current_pos = 0;
    let mut frequency_cnt = HashMap::<char, u32>::new();
    for color in input.chars() {
        frequency_cnt
            .entry(color)
            .and_modify(|v| *v += 1)
            .or_insert(1);
    }

    // Total len instructions
    for _ in 0..input.len() {
        // Greedy, always find the best available instruction for the current pos
        for i in 0..6 {
            let target_pos = get_next_best_option(current_pos, i);
            let next_key = INSTRUCTIONS.get(target_pos).unwrap();
            #[cfg(test)]
            println!("i:{:?} {}", i, next_key);
            match frequency_cnt.get(next_key) {
                // If still available use it
                Some(n) if *n > 0 => {
                    // Update Cnt
                    frequency_cnt.entry(*next_key).and_modify(|v| *v -= 1);
                    // Move by
                    let distance_diff = target_pos as i32 - current_pos;
                    let moved_by = match distance_diff {
                        // Move right, no need to wrap
                        1.. => distance_diff,
                        // Move whole length
                        0 => 6,
                        // Move right, with wrap
                        _ => distance_diff + 6,
                    };

                    #[cfg(test)]
                    println!("diff:{:?} - moved_by:{:?}", distance_diff, moved_by);
                    current_pos = (current_pos + moved_by) % 6;
                    total_distance += moved_by;
                    break;
                }
                // If not available go try next best
                _ => (),
            }
        }
    }

    total_distance
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "obbvb";
        let input2 = "roygbv";
        let input3 = "vbgyor";
        let input4 = "vvvvvv";
        assert_eq!(part1(input1), 16);
        assert_eq!(part1(input2), 11);
        assert_eq!(part1(input3), 30);
        assert_eq!(part1(input4), 35);
    }

    #[test]
    fn part2_example() {
        let input1 = "rybryb";
        let input2 = "vrvbvg";
        let input3 = "groovyyoyo";
        let input4 = "roygbvroygbvroygbv";
        assert_eq!(part2(input1), 32);
        assert_eq!(part2(input2), 33);
        assert_eq!(part2(input3), 55);
        assert_eq!(part2(input4), 103);
    }
}
