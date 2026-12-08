#[cfg(test)]
use std::println;

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

fn part1(input: &str) -> String {
    let mut input_lines = input.lines();
    let mut seed = input_lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string();
    let start = input_lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = input_lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    // let

    let mut round = 1;
    let target_len = start + length;

    while seed.len() < target_len - round {
        let copy = &seed[0..round];
        let rev: String = copy.chars().rev().collect();
        // discard the first letter, as it is not need in next round
        seed = format!("{}{}", &seed[1..], rev);
        #[cfg(test)]
        println!("{:?} {:?}", seed, round);
        round += 1;
    }

    #[cfg(test)]
    println!("{:?} {:?} {:?}", seed, start, length);
    // seed.clone()[start..start + length]
    let start_index = start - round;
    let end_index = start_index + length;

    seed[start_index..end_index].to_string()
}

fn part2(input: &str) -> String {
    let mut input_lines = input.lines();
    let mut seed = input_lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .to_string();
    let start = input_lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap()
        + 100000000000000;
    let length = input_lines
        .next()
        .unwrap()
        .split(" ")
        .last()
        .unwrap()
        .parse::<usize>()
        .unwrap();

    // let

    let mut round = 1;
    let target_len = start + length;

    while seed.len() < target_len - round {
        let copy = &seed[0..round];
        let rev: String = copy.chars().rev().collect();
        // discard the first letter, as it is not need in next round
        seed = format!("{}{}", &seed[1..], rev);
        #[cfg(test)]
        println!("{:?} {:?}", seed, round);
        round += 1;
        println!("{:?} + {:?}", seed.len(), round)
    }

    #[cfg(test)]
    println!("{:?} {:?} {:?}", seed, start, length);
    // seed.clone()[start..start + length]
    let start_index = start - round;
    let end_index = start_index + length;

    seed[start_index..end_index].to_string()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(part1(input1), "dceacbed");
    }

    #[test]
    fn part2_example() {
        let input1 = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(part2(input1), "edebcaac");
    }
}
