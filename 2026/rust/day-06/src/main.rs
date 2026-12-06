use std::collections::{HashMap, HashSet};
#[cfg(test)]
use std::println;

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

fn part1(input: &str) -> i32 {
    let mut adjacency_list = HashMap::<i32, HashSet<i32>>::new();
    input.lines().for_each(|v| {
        // 5-7,6,2
        // 1222-346,1627,103
        let mut parsed = v.split("-");
        let source = parsed.next().unwrap().parse::<i32>().unwrap();
        let targets = parsed
            .next()
            .unwrap()
            .split(",")
            .map(|v| v.parse::<i32>().unwrap())
            .collect::<Vec<i32>>();

        #[cfg(test)]
        println!("{:?} {:?}", source, targets);
        // Use adjacency list to represent the directed graph
        adjacency_list
            .entry(source)
            .or_insert(HashSet::<i32>::new());

        targets.iter().for_each(|target| {
            adjacency_list
                .entry(source)
                .and_modify(|set| {
                    set.insert(*target);
                })
                .or_insert(HashSet::<i32>::from([*target]));

            adjacency_list
                .entry(*target)
                .and_modify(|set| {
                    set.insert(source);
                })
                .or_insert(HashSet::<i32>::from([source]));
        });
    });

    // Loop throught the grid, each iteration remove outer ring (nodes with connection <= 3)
    // This make the grid smaller by 2 7x7 -> 5x5 -> 3x3 -> 1x1
    // Stop when there is only 1 node left
    while adjacency_list.keys().len() > 1 {
        #[cfg(test)]
        println!("{:?}", adjacency_list);

        // Find outer ring nodes (nodes with connection <=3)
        let remove_nodes = adjacency_list
            .iter()
            .filter(|(_, value)| value.len() <= 3)
            .map(|(key, _)| *key)
            .collect::<Vec<i32>>();

        // Update adjacency list
        for (key, value) in adjacency_list.iter_mut() {
            // If it is outer node
            if remove_nodes.contains(key) {
                value.clear();
            }
            // If it is internode, update the connection in adjacency list
            remove_nodes.iter().for_each(|v| {
                value.remove(v);
            });
        }
        // remove empty list
        remove_nodes.iter().for_each(|v| {
            adjacency_list.remove(v);
        });
    }

    #[cfg(test)]
    println!("{:?}", adjacency_list.keys().next());
    *adjacency_list.keys().next().unwrap()
}

fn part2(input: &str) -> i32 {
    todo!();
    0
}

#[cfg(test)]
mod test {
    use std::todo;

    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(part1(input1), 6);
    }

    #[test]
    fn part2_example() {
        todo!();
        // let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        // assert_eq!(part2(input1), 35332647);
    }
}
