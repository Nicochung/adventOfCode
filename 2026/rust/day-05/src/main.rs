use std::collections::{HashSet, VecDeque};
#[cfg(test)]
use std::println;

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

fn append_a(value: i32, a: i32) -> i32 {
    value * 10 + a
}

fn multiple_a(value: i32, a: i32) -> i32 {
    value * a
}

fn divide_a(value: i32, a: i32) -> i32 {
    value / a
}

fn replace_a_by_b(value: i32, a: i32, b: i32) -> i32 {
    value
        .to_string()
        .replace(&a.to_string(), &b.to_string())
        .parse::<i32>()
        .unwrap()
}

// Repeatly divide decimal by 8, and store remainder. remainders represent octal digits in reverse order
fn decimal_to_octal(mut value: i32) -> i32 {
    let mut remainders: Vec<i32> = vec![];
    while value > 0 {
        remainders.push(value % 8);
        value = value / 8;
    }
    // Form the decimal with reverse order
    let mut digit = 0;
    remainders.iter().fold(0, |acc, x| {
        let v = acc + x * 10_i32.pow(digit);
        digit += 1;
        v
    })
}

// Remove right most digit, if no digit then 0;
fn bksp(value: i32) -> i32 {
    value / 10
}

fn dfs(cur: i32, depth: i32, operations: &Vec<&str>, hash_set: &mut HashSet<i32>) {
    #[cfg(test)]
    println!("{cur} {depth}");

    if depth >= 3 {
        (*hash_set).insert(cur);
        return;
    }
    (*hash_set).insert(cur);
    operations.iter().for_each(|operation| {
        match *operation {
            "bksp" => dfs(bksp(cur), depth + 1, operations, hash_set),
            "oct" => dfs(decimal_to_octal(cur), depth + 1, operations, hash_set),
            op => {
                // Match the remaining 4 ops and extract a and b
                // "A" => dfs(append_a(cur, a), depth + 1, operations, hash_set),
                if op.len() == 1 {
                    let a = &op[0..=0].parse::<i32>().unwrap();
                    return dfs(append_a(cur, *a), depth + 1, operations, hash_set);
                }
                // "*A" => dfs(multiple_a(cur, a), depth + 1, operations, hash_set),
                if op.starts_with("*") {
                    let a = &op[1..=1].parse::<i32>().unwrap();
                    return dfs(multiple_a(cur, *a), depth + 1, operations, hash_set);
                }
                if op.starts_with("/") {
                    let a = &op[1..=1].parse::<i32>().unwrap();
                    return dfs(divide_a(cur, *a), depth + 1, operations, hash_set);
                }
                let a = &op[0..=0].parse::<i32>().unwrap();
                let b = &op[3..=3].parse::<i32>().unwrap();
                dfs(replace_a_by_b(cur, *a, *b), depth + 1, operations, hash_set);
            }
        }
    })
}

fn part1(input: &str) -> i32 {
    let operations: Vec<&str> = input
        .split(" ")
        .map(|v| v.trim_start_matches('[').trim_end_matches(']'))
        .collect();
    #[cfg(test)]
    println!("{:?}", operations);
    let mut unique_num = HashSet::<i32>::new();
    // dfs with depth condition to stop depth 3
    dfs(0, 0, &operations, &mut unique_num);
    #[cfg(test)]
    println!("{:?}", unique_num);
    unique_num.iter().sum()
}

// DFS2 Out of memory
fn dfs2(cur: i32, depth: i32, operations: &Vec<&str>, hash_set: &mut Vec<bool>) {
    #[cfg(test)]
    println!("{cur} {depth}");

    if cur > 9999 {
        #[cfg(test)]
        println!("Stop reach exceed 9999 {}", cur);
        return;
    }
    if (*hash_set)[cur as usize] {
        #[cfg(test)]
        println!("Stop reach duplicate {}", cur);
        return;
    }
    // if depth > 5 {
    //     return;
    // }
    (*hash_set)[cur as usize] = true;
    operations.iter().for_each(|operation| {
        match *operation {
            "bksp" => dfs2(bksp(cur), depth + 1, operations, hash_set),
            "oct" => dfs2(decimal_to_octal(cur), depth + 1, operations, hash_set),
            op => {
                // Match the remaining 4 ops and extract a and b
                // "A" => dfs(append_a(cur, a), depth + 1, operations, hash_set),
                if op.len() == 1 {
                    let a = &op[0..=0].parse::<i32>().unwrap();
                    return dfs2(append_a(cur, *a), depth + 1, operations, hash_set);
                }
                // "*A" => dfs(multiple_a(cur, a), depth + 1, operations, hash_set),
                if op.starts_with("*") {
                    let a = &op[1..=1].parse::<i32>().unwrap();
                    return dfs2(multiple_a(cur, *a), depth + 1, operations, hash_set);
                }
                if op.starts_with("/") {
                    let a = &op[1..=1].parse::<i32>().unwrap();
                    return dfs2(divide_a(cur, *a), depth + 1, operations, hash_set);
                }
                let a = &op[0..=0].parse::<i32>().unwrap();
                let b = &op[3..=3].parse::<i32>().unwrap();
                dfs2(replace_a_by_b(cur, *a, *b), depth + 1, operations, hash_set);
            }
        }
    })
}

fn part2(input: &str) -> i32 {
    let operations: Vec<&str> = input
        .split(" ")
        .map(|v| v.trim_start_matches('[').trim_end_matches(']'))
        .collect();
    let mut grid: Vec<bool> = vec![false; 10000];
    // Try with bfs
    let mut queue: VecDeque<i32> = VecDeque::new();
    queue.push_back(0);

    while !queue.is_empty() {
        let value = queue.pop_front().unwrap();
        // val already exist or exceed 9999
        if value >= 10000 || grid[value as usize] {
            continue;
        }
        grid[value as usize] = true;
        operations.iter().for_each(|operation| {
            let new_value = match *operation {
                "bksp" => bksp(value),
                "oct" => decimal_to_octal(value),
                op => {
                    // Match the remaining 4 ops and extract a and b
                    if op.len() == 1 {
                        let a = &op[0..=0].parse::<i32>().unwrap();
                        append_a(value, *a)
                    } else if op.starts_with("*") {
                        let a = &op[1..=1].parse::<i32>().unwrap();
                        multiple_a(value, *a)
                    } else if op.starts_with("/") {
                        let a = &op[1..=1].parse::<i32>().unwrap();
                        divide_a(value, *a)
                    } else {
                        let a = &op[0..=0].parse::<i32>().unwrap();
                        let b = &op[3..=3].parse::<i32>().unwrap();
                        replace_a_by_b(value, *a, *b)
                    }
                }
            };
            queue.push_back(new_value);
        });
    }

    grid.iter().enumerate().fold(
        0,
        |acc, (idx, exist): (usize, &bool)| {
            if *exist { acc + idx as i32 } else { acc as i32 }
        },
    ) as i32
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_append_a() {
        assert_eq!(append_a(0, 3), 3);
        assert_eq!(append_a(3, 3), 33);
    }

    #[test]
    fn test_multiple_a() {
        assert_eq!(multiple_a(0, 11), 0);
        assert_eq!(multiple_a(123, 11), 1353);
    }

    #[test]
    fn test_divide_a() {
        assert_eq!(divide_a(118, 7), 16);
        assert_eq!(divide_a(16, 7), 2);
    }

    #[test]
    fn test_replace_a_by_b() {
        assert_eq!(replace_a_by_b(101, 1, 8), 808);
        assert_eq!(replace_a_by_b(0, 0, 8), 8);
    }

    #[test]
    fn test_decimal_to_octal() {
        assert_eq!(decimal_to_octal(123), 173);
        assert_eq!(decimal_to_octal(173), 255);
    }

    #[test]
    fn test_bksp() {
        assert_eq!(bksp(26), 2);
        assert_eq!(bksp(2), 0);
        assert_eq!(bksp(0), 0);
    }

    #[test]
    fn part1_example() {
        let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input1), 4268);
    }

    #[test]
    fn part2_example() {
        let input1 = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input1), 35332647);
    }
}
