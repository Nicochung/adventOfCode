#[cfg(test)]
use std::println;
use std::{
    collections::{HashMap, HashSet},
    vec,
};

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
    #[cfg(test)]
    println!("{:?}", adjacency_list);
    // Form a grid with any one of the corner as 0,0
    // Try to fit the coor of ID 1, 2, 3,
    // If valid, find coor of ID 2026, else rotate 90deg
    let nodes_len = adjacency_list.len();
    // Form a n * n grid;
    let n = nodes_len.isqrt();
    let mut grid: Vec<Vec<i32>> = vec![vec![0; n]; n];

    // Pick a corner and make it as (0,0)
    let (starting_corner, _) = adjacency_list
        .iter()
        .find(|(_, set)| set.len() == 2)
        .unwrap();

    let outer_ring = adjacency_list
        .iter()
        .filter(|(_, value)| value.len() <= 3)
        .map(|(key, _)| *key)
        .collect::<HashSet<i32>>();

    // Pick next node, use starting_corner as initial node
    // let mut next_node = *starting_corner;
    let mut next_node = 1;
    let mut priority: Vec<i32> = vec![];
    let mut temp_row: Vec<i32> = vec![];

    for i in 0..n {
        for j in 0..n {
            if i == 0 {
                grid[i][j] = next_node;
                let neighbour_nodes = adjacency_list.get(&grid[i][j]).unwrap();
                // Use outer_ring to help find the first row, since corner/edge must have <= 3 connection
                next_node = *neighbour_nodes
                    .iter()
                    .find(|v| outer_ring.contains(v))
                    .unwrap();
                // not_chosen will be None for the last col
                let not_chosen = *neighbour_nodes
                    .iter()
                    .find(|v| *v != &next_node)
                    .unwrap_or(&0);
                // Special case for first row last element, as second row last element is also a outer ring node
                temp_row.push(if j == n - 1 { next_node } else { not_chosen });
            } else {
                grid[i][j] = priority[j];
                if i != n - 1 {
                    let neighbour_nodes = adjacency_list.get(&grid[i][j]).unwrap();
                    // not_chosen will be None for the last col
                    let not_chosen = *neighbour_nodes
                        .iter()
                        .find(|v| !priority.contains(v))
                        .unwrap_or(&0);
                    temp_row.push(not_chosen);
                }
            }

            // Clear up adjacency list
            for (key, value) in adjacency_list.iter_mut() {
                if *key == grid[i as usize][j as usize] {
                    value.clear();
                }
                value.remove(&grid[i as usize][j as usize]);
            }
            // Remove visited value
            adjacency_list.remove(&grid[i as usize][j as usize]);
        }
        priority = temp_row.clone();
        temp_row.clear();
        #[cfg(test)]
        println!("{:?}", grid);
    }
    // #[cfg(test)]
    // println!("{:?}", grid);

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
        let input2 = "1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
23-24
24-25";
        assert_eq!(part1(input1), 6);
        assert_eq!(part1(input2), 13);
    }

    #[test]
    fn part2_example() {
        let input1 = "1-2,6
2-3,7
3-4,8
4-5,9
5-10
6-7,11
7-8,12
8-9,13
9-10,14
10-15
11-12,16
12-13,17
13-14,18
14-15,19
15-20
16-17,21
17-18,22
18-19,23
19-20,24
20-25
21-22
22-23
23-24
24-25";
        assert_eq!(part2(input1), 0);
    }
}
