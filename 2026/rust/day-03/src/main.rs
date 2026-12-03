#[cfg(test)]
use std::println;
use std::{collections::HashMap, todo};

fn main() {
    let input1 = include_str!("input1.txt");
    let input2 = include_str!("input2.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

fn part1(input: &str) -> i32 {
    // 2D Array to store the input
    let mut cnt = 0;
    let mut vec: Vec<Vec<char>> = vec![];
    input.lines().for_each(|v| vec.push(v.chars().collect()));

    // Traverse throught the 2D array
    let n = vec.len();
    for i in 0..n - 1 {
        for j in 0..n - 1 {
            let mut possible_length = vec![];
            if vec[i][j] == '#' {
                // Find all Top right # and store the length
                for k in j + 1..n {
                    if vec[i][k] == '#' {
                        possible_length.push(k - j);
                    }
                }
            }

            // From possible length, see if there is corresponding bottom left # and bottom right #
            let square: i32 = possible_length
                .iter()
                .map(|len| {
                    // Check index bound
                    if i + len >= n || j + len >= n {
                        return 0;
                    }
                    if vec[i + len][j] == '#' && vec[i + len][j + len] == '#' {
                        1
                    } else {
                        0
                    }
                })
                .sum();
            cnt += square;
        }
    }

    #[cfg(test)]
    println!("{:?}", cnt);

    cnt
}

fn part2(input: &str) -> i32 {
    // 2D Array to store the input
    let mut cnt = 0;
    let mut vec: Vec<Vec<char>> = vec![];
    input.lines().for_each(|v| vec.push(v.chars().collect()));

    todo!();
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "#...#
.....
.....
.....
#...#";
        let input2 = "#.###
.##.#
##.##
.#.#.
.##.#";
        let input3 = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let input4 = "#.#.#
.....
#.#.#
.....
#.#.#";
        let input5 = "#####
#####
#####
#####
#####";
        assert_eq!(part1(input1), 1);
        assert_eq!(part1(input2), 1);
        assert_eq!(part1(input3), 2);
        assert_eq!(part1(input4), 5);
        assert_eq!(part1(input5), 30);
    }

    #[test]
    fn part2_example() {
        let input1 = "#...#
.....
.....
.....
#...#";
        let input2 = ".#...
....#
.....
#....
...#.";
        let input3 = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let input4 = "#.###
.##.#
##.##
.#.#.
.##.#";
        let input5 = "#####
#####
#####
#####
#####";
        assert_eq!(part1(input1), 1);
        assert_eq!(part1(input2), 1);
        assert_eq!(part1(input3), 6);
        assert_eq!(part1(input4), 5);
        assert_eq!(part1(input5), 196);
    }
}
