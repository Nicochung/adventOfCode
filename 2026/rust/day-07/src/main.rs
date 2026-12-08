#[cfg(test)]
use std::println;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    todo,
};

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{:?}", part1(input1));
    println!("{:?}", part2(input2));
}

#[derive(Debug)]
struct FromInstruction {
    source: String,
    target: String,
    coor: (i32, i32),
}

#[derive(Debug)]
struct BetweenInstruction {
    target: String,
    source_a: String,
    source_b: String,
}

fn part1(input: &str) -> (i32, i32) {
    let mut coor_map = HashMap::<String, (i32, i32)>::new();
    let mut from_instructions: Vec<FromInstruction> = vec![];
    let mut between_instructions: Vec<BetweenInstruction> = vec![];
    input.lines().for_each(|v| {
        if v.contains("is at") {
            // A is at x,y
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let key = splited_strings.first().unwrap();
            let coor: Vec<&str> = splited_strings.last().unwrap().split(",").collect();
            let x: i32 = coor.first().unwrap().parse().unwrap();
            let y: i32 = coor.last().unwrap().parse().unwrap();
            coor_map.insert(key.to_string(), (x, y));
        } else if v.contains("from") {
            // A is x,y from B
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let target = splited_strings.first().unwrap();
            let source = splited_strings.last().unwrap();
            let coor: Vec<&str> = splited_strings.get(2).unwrap().split(",").collect();
            let x: i32 = coor.first().unwrap().parse().unwrap();
            let y: i32 = coor.last().unwrap().parse().unwrap();
            from_instructions.push(FromInstruction {
                source: source.to_string(),
                target: target.to_string(),
                coor: (x, y),
            });
        } else {
            // A is between B and C
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let target = splited_strings.get(0).unwrap();
            let source_a = splited_strings.get(3).unwrap();
            let source_b = splited_strings.get(5).unwrap();
            between_instructions.push(BetweenInstruction {
                target: target.to_string(),
                source_a: source_a.to_string(),
                source_b: source_b.to_string(),
            });
        }
    });
    #[cfg(test)]
    println!(
        "{:?} {:?} {:?}",
        coor_map, from_instructions, between_instructions
    );

    while !coor_map.contains_key("SHOVEL") {
        #[cfg(test)]
        println!("{} {}", from_instructions.len(), between_instructions.len());
        from_instructions.retain(|instructions: &FromInstruction| {
            let FromInstruction {
                coor,
                source,
                target,
            } = instructions;

            if coor_map.contains_key(source) {
                let source_coor = coor_map.get(source).unwrap();
                let target_coor = (coor.0 + source_coor.0, coor.1 + source_coor.1);
                coor_map.insert(target.to_string(), target_coor);
                false
            } else {
                true
            }
        });
        between_instructions.retain(|instructions: &BetweenInstruction| {
            let BetweenInstruction {
                source_a,
                source_b,
                target,
            } = instructions;

            if coor_map.contains_key(source_a) && coor_map.contains_key(source_b) {
                let source_a_coor = coor_map.get(source_a).unwrap();
                let source_b_coor = coor_map.get(source_b).unwrap();

                let target_coor = (
                    (source_a_coor.0 + source_b_coor.0) / 2,
                    (source_a_coor.1 + source_b_coor.1) / 2,
                );
                coor_map.insert(target.to_string(), target_coor);
                false
            } else {
                true
            }
        });
    }

    *coor_map.get("SHOVEL").unwrap()
}

fn part2(input: &str) -> (i32, i32) {
    let mut coor_map = HashMap::<String, (i32, i32)>::new();
    let mut from_instructions: Vec<FromInstruction> = vec![];
    let mut between_instructions: Vec<BetweenInstruction> = vec![];
    input.lines().for_each(|v| {
        if v.contains("is at") {
            // A is at x,y
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let key = splited_strings.first().unwrap();
            let coor: Vec<&str> = splited_strings.last().unwrap().split(",").collect();
            let x: i32 = coor.first().unwrap().parse().unwrap();
            let y: i32 = coor.last().unwrap().parse().unwrap();
            coor_map.insert(key.to_string(), (x, y));
        } else if v.contains("from") {
            // A is x,y from B
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let target = splited_strings.first().unwrap();
            let source = splited_strings.last().unwrap();
            let coor: Vec<&str> = splited_strings.get(2).unwrap().split(",").collect();
            let x: i32 = coor.first().unwrap().parse().unwrap();
            let y: i32 = coor.last().unwrap().parse().unwrap();
            from_instructions.push(FromInstruction {
                source: source.to_string(),
                target: target.to_string(),
                coor: (x, y),
            });
        } else {
            // A is between B and C
            let splited_strings: Vec<&str> = v.split(" ").collect();
            let target = splited_strings.get(0).unwrap();
            let source_a = splited_strings.get(3).unwrap();
            let source_b = splited_strings.get(5).unwrap();
            between_instructions.push(BetweenInstruction {
                target: target.to_string(),
                source_a: source_a.to_string(),
                source_b: source_b.to_string(),
            });
        }
    });
    #[cfg(test)]
    println!(
        "{:?} {:?} {:?}",
        coor_map, from_instructions, between_instructions
    );

    while !coor_map.contains_key("X") {
        // #[cfg(test)]
        println!("{} {}", from_instructions.len(), between_instructions.len());
        from_instructions.retain(|instructions: &FromInstruction| {
            let FromInstruction {
                coor,
                source,
                target,
            } = instructions;

            if coor_map.contains_key(source) {
                let source_coor = coor_map.get(source).unwrap();
                let target_coor = (coor.0 + source_coor.0, coor.1 + source_coor.1);
                coor_map.insert(target.to_string(), target_coor);
                false
            } else {
                true
            }
        });
        between_instructions.retain(|instructions: &BetweenInstruction| {
            let BetweenInstruction {
                source_a,
                source_b,
                target,
            } = instructions;

            if coor_map.contains_key(source_a) && coor_map.contains_key(source_b) {
                let source_a_coor = coor_map.get(source_a).unwrap();
                let source_b_coor = coor_map.get(source_b).unwrap();

                let target_coor = (
                    (source_a_coor.0 + source_b_coor.0) / 2,
                    (source_a_coor.1 + source_b_coor.1) / 2,
                );
                coor_map.insert(target.to_string(), target_coor);
                false
            } else {
                true
            }
        });
    }

    *coor_map.get("X").unwrap()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!(part1(input1), (10185, 13797));
    }
}
