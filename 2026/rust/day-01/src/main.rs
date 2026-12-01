use std::collections::HashMap;

fn main() {
    let input1 = include_str!("input1.txt");
    let input2 = include_str!("input2.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

fn part1(input: &str) -> i32 {
    // Count the appearance of each id
    // Use hash map?
    let mut frequency_cnt = HashMap::<i32, i32>::new();
    input.lines().for_each(|v| {
        let key = v.parse::<i32>().unwrap();
        match frequency_cnt.get(&key) {
            Some(cnt) => frequency_cnt.insert(key, cnt + 1),
            None => frequency_cnt.insert(key, 1),
        };
    });
    // Sort array value DESC or use max heap?
    // Does HashMap has Ord trait?
    let mut temp: Vec<(&i32, &i32)> = frequency_cnt.iter().collect();
    temp.sort_by(|a, b| b.1.cmp(a.1));
    #[cfg(test)]
    println!("{:?}", frequency_cnt);
    #[cfg(test)]
    println!("{:?}", temp);

    let (left, _) = temp.split_at(3);
    let mut sum = 1;
    for (key, _value) in left.iter() {
        sum = sum * *key;
    }
    sum
}

fn part2(input: &str) -> i32 {
    // Count the appearance of each id
    // Use hash map?
    let mut frequency_cnt = HashMap::<i32, i32>::new();
    input.lines().for_each(|v| {
        let key = v.parse::<i32>().unwrap();
        match frequency_cnt.get(&key) {
            Some(cnt) => frequency_cnt.insert(key, cnt + 1),
            None => frequency_cnt.insert(key, 1),
        };
    });
    // Sort array value ASC or use max heap?
    // Does HashMap has Ord trait?
    let mut temp: Vec<(&i32, &i32)> = frequency_cnt.iter().collect();
    temp.sort_by(|a, b| a.1.cmp(b.1));
    #[cfg(test)]
    println!("{:?}", frequency_cnt);
    #[cfg(test)]
    println!("{:?}", temp);

    let (left, _) = temp.split_at(3);
    let mut sum = 1;
    for (key, _value) in left.iter() {
        sum = sum * *key;
    }
    sum
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part1(input), 186276);
    }

    #[test]
    fn part2_example() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part2(input), 193050);
    }
}
