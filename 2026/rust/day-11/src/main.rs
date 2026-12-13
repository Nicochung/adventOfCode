#[cfg(test)]
use std::println;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    todo,
};

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{:?}", part1(input1, 2026));
    println!("{:?}", part2(input2));
}

fn part1(input: &str, target: i64) -> i64 {
    let mut acc = target;
    input.lines().for_each(|v| {
        if v.contains("if") {
            // Conditional statement
            // acc = acc + 48 if acc < 460
            // [acc, =, acc, +, 48, if, acc, < , 460]
            // acc = 2109 - acc if acc > 1055
            // [acc, =, 2109, -, acc, if, acc, > , 1055]
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let len = splited_strings.len();
            let first_value = if splited_strings[2] == "acc" {
                acc
            } else {
                splited_strings[2].parse::<i64>().unwrap()
            };
            let operator = splited_strings[3];
            let second_value = if splited_strings[4] == "acc" {
                acc
            } else {
                splited_strings[4].parse::<i64>().unwrap()
            };

            let condition_compare_operator = splited_strings[len - 2];
            let condition_value = splited_strings[len - 1].parse::<i64>().unwrap();
            #[cfg(test)]
            println!(
                "{} {} {} {} {}",
                first_value, operator, second_value, condition_compare_operator, condition_value
            );
            let should_evaluate = if condition_compare_operator == "<" {
                acc < condition_value
            } else {
                acc > condition_value
            };

            if should_evaluate {
                if operator == "+" {
                    acc = first_value + second_value;
                } else {
                    acc = first_value - second_value;
                }
            }
        } else {
            // add/sub statement
            // acc = 1538 - acc
            // [acc, =, 1538, -, acc]
            // acc = acc + 513
            // [acc, =, acc, +, 513]
            let splited_strings: Vec<&str> = v.split(" ").collect();

            let first_value = if splited_strings[2] == "acc" {
                acc
            } else {
                splited_strings[2].parse::<i64>().unwrap()
            };
            let operator = splited_strings[3];
            let second_value = if splited_strings[4] == "acc" {
                acc
            } else {
                splited_strings[4].parse::<i64>().unwrap()
            };

            #[cfg(test)]
            println!("{} {} {}", first_value, operator, second_value);
            if operator == "+" {
                acc = first_value + second_value;
            } else {
                acc = first_value - second_value;
            }
        }
    });
    acc
}

fn part2(input: &str) -> i64 {
    todo!()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!(part1(input1, 2026), 3545);
        assert_eq!(part1(input1, 412), 2026);
        assert_eq!(part1(input1, 507), 2026);
    }

    //     #[test]
    //     fn part2_example() {
    //         let input1 = "acc = acc + 48 if acc < 460
    // acc = 1538 - acc
    // acc = 2109 - acc if acc > 1055
    // acc = acc + 513
    // acc = acc + -8 if acc > 1554
    // acc = 3937 - acc
    // acc = 4773 - acc if acc > 2385
    // acc = acc + 1 if acc > 2380
    // acc = 4765 - acc if acc < 2382
    // acc = acc + -1 if acc < 2384
    // acc = 4769 - acc if acc < 2385
    // acc = acc + -359";
    //         assert_eq!(part2(input1), 40);
    //     }
}
