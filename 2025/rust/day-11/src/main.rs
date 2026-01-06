use std::collections::{HashMap, HashSet, VecDeque};

fn main() {
    let input1 = include_str!("input1.txt");
    println!("{}", part1(input1));

    let input2 = include_str!("input2.txt");
    println!("{}", part2(input2));
}

fn count(src: &str, dest: &str, adjacency_list: &HashMap<&str, Vec<&str>>) -> i32 {
    if src == dest {
        1
    } else {
        adjacency_list
            .get(src)
            .unwrap()
            .iter()
            .map(|v| count(v, dest, adjacency_list))
            .sum()
    }
}

fn part1(input: &str) -> String {
    let mut adjacency_list = HashMap::new();
    input.lines().for_each(|v| {
        let mut iter = v.split_whitespace();
        let key = iter.next().unwrap();
        // Remove trailing semicolon
        let key = &key[0..key.len() - 1];
        let list = iter.collect::<Vec<&str>>();
        // println!("{:?} {:?}", key, list);
        adjacency_list.insert(key, list);
    });
    // println!("{:?}", adjacency_list);
    // BFS or dfs?
    // let mut valid_path = HashSet::<String>::new();
    // let mut to_visit_queue = VecDeque::new();

    // // Key, current path
    // to_visit_queue.push_back(("you", "you".to_string()));

    // while !to_visit_queue.is_empty() {
    //     let (key, current_path) = to_visit_queue.pop_front().unwrap();

    //     let list = adjacency_list.get(key).unwrap();
    //     for target in list {
    //         // if current_path contains target, don't revisit to avoid loop
    //         if current_path.contains(target) {
    //             continue;
    //         }
    //         if *target == "out" {
    //             valid_path.insert(format!("{current_path}_{target}"));
    //         } else {
    //             to_visit_queue.push_back((target, format!("{current_path}_{target}",)));
    //         }
    //     }
    // }

    fn count(src: &str, dest: &str, adjacency_list: &HashMap<&str, Vec<&str>>) -> i32 {
        if src == dest {
            1
        } else {
            adjacency_list
                .get(src)
                .unwrap_or(&vec![])
                .iter()
                .map(|v| count(v, dest, adjacency_list))
                .sum()
        }
    }

    format!("{}", count("you", "out", &adjacency_list))
}

fn part2(input: &str) -> String {
    let mut adjacency_list = HashMap::new();
    input.lines().for_each(|v| {
        let mut iter = v.split_whitespace();
        let key = iter.next().unwrap();
        // Remove trailing semicolon
        let key = &key[0..key.len() - 1];
        let list = iter.collect::<Vec<&str>>();
        // println!("{:?} {:?}", key, list);
        adjacency_list.insert(key, list);
    });
    // println!("{:?}", adjacency_list);
    let mut memorized = HashMap::<String, u64>::new();

    fn count(
        src: &str,
        dest: &str,
        adjacency_list: &HashMap<&str, Vec<&str>>,
        memorized: &mut HashMap<String, u64>,
    ) -> u64 {
        let key = format!("{src}_{dest}");
        if memorized.contains_key(&key) {
            return *memorized.get(&key).unwrap();
        }

        if src == dest {
            1
        } else {
            // Sum all the path from children -> destination
            let sum = adjacency_list
                .get(src)
                .unwrap_or(&vec![])
                .iter()
                .map(|v| count(v, dest, adjacency_list, memorized))
                .sum();
            memorized.insert(key, sum);
            sum
        }
    }

    let sum = count("svr", "dac", &adjacency_list, &mut memorized)
        * count("dac", "fft", &adjacency_list, &mut memorized)
        * count("fft", "out", &adjacency_list, &mut memorized);

    let sum2 = count("svr", "fft", &adjacency_list, &mut memorized)
        * count("fft", "dac", &adjacency_list, &mut memorized)
        * count("dac", "out", &adjacency_list, &mut memorized);

    println!("sum: {:?}", sum + sum2);
    format!("{}", sum + sum2)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input = "aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";
        assert_eq!(part1(input), "5");
    }

    #[test]
    fn part2_example() {
        let input = "svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";
        assert_eq!(part2(input), "2");
    }
}
