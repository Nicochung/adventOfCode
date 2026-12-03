use itertools::Itertools;
use std::collections::HashSet;
#[cfg(test)]
use std::println;

fn main() {
    let input1 = include_str!("input1.txt");
    let input2 = include_str!("input2.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

// fn part1(input: &str) -> i32 {
//     // 2D Array to store the input
//     let mut cnt = 0;
//     let mut vec: Vec<Vec<char>> = vec![];
//     input.lines().for_each(|v| vec.push(v.chars().collect()));

//     // Traverse through the 2D array
//     let n = vec.len();
//     for i in 0..n - 1 {
//         for j in 0..n - 1 {
//             if vec[i][j] == '#' {
//                 // Find all possible top right #
//                 for k in j + 1..n {
//                     if vec[i][k] == '#' {
//                         // Check corresponding bottom left # and bottom right #
//                         let len = k - j;

//                         if i + len >= n || j + len >= n {
//                             continue;
//                         }
//                         if vec[i + len][j] == '#' && vec[i + len][j + len] == '#' {
//                             cnt += 1;
//                         }
//                     }
//                 }
//             }
//         }
//     }

//     #[cfg(test)]
//     println!("{:?}", cnt);

//     cnt
// }

fn part1(input: &str) -> i32 {
    // Hashset to store all # in the grid
    let mut cnt = 0;
    let mut points = Vec::<(i32, i32)>::new();
    for (i, v) in input.lines().enumerate() {
        for (j, char) in v.chars().enumerate() {
            if char == '#' {
                points.push((i as i32, j as i32));
            }
        }
    }
    // #[cfg(test)]
    // println!("{:?}", points);
    // Make group the points by their y value, make combinations of 2
    for (y, chunk) in &points.iter().chunk_by(|ele| ele.0) {
        // #[cfg(test)]
        // println!("{:?} {:?}", y, chunk);
        for [a, b] in chunk.array_combinations() {
            let diff = b.1 - a.1;
            let has_a_corner = points.contains(&(y + diff, a.1));
            let has_b_corner = points.contains(&(y + diff, b.1));
            #[cfg(test)]
            println!("{:?} {:?}", a, b);
            if has_a_corner && has_b_corner {
                cnt += 1;
            }
        }
    }
    cnt
}

// fn part2(input: &str) -> i32 {
//     // 2D Array to store the input
//     let mut cnt = 0;
//     let mut vec: Vec<Vec<char>> = vec![];
//     input.lines().for_each(|v| vec.push(v.chars().collect()));

//     // Traverse through the 2D array
//     let n = vec.len();
//     for i in 0..n - 1 {
//         for j in 0..n - 1 {
//             let mut path = vec![];
//             if vec[i][j] == '#' {
//                 for k in j + 1..n {
//                     // Find non-rotate squares
//                     if vec[i][k] == '#' {
//                         let len = k - j;
//                         if i + len >= n || j + len >= n {
//                             continue;
//                         }
//                         if vec[i + len][j] == '#' && vec[i + len][j + len] == '#' {
//                             cnt += 1;
//                         }
//                     }
//                 }
//                 #[cfg(test)]
//                 println!("Reach Top Left at {i} {j}");
//                 for k in j + 1..n {
//                     path.push((i, j));
//                     // Find rotate squares
//                     // Top right must on the next line or later line
//                     // TODO optimized end condition / branch cutting
//                     for l in i + 1..n {
//                         let di = l - i;
//                         let dj = k - j;
//                         #[cfg(test)]
//                         println!("di dj {di} {dj}");
//                         // Check top right
//                         let i = i + dj;
//                         let j = j + di;
//                         if i >= n || j >= n || vec[i][j] != '#' {
//                             continue;
//                         }
//                         #[cfg(test)]
//                         println!("Reach Top right at {i} {j}");
//                         path.push((i, j));
//                         // Check bottom right
//                         let i = i + di;
//                         let j = (j as i32) - (dj as i32);
//                         if i >= n || j < 0 || vec[i][j as usize] != '#' {
//                             continue;
//                         }
//                         #[cfg(test)]
//                         println!("Reach bottom right at {i} {j}");
//                         path.push((i, j as usize));
//                         // Check bottom left
//                         let i = (i as i32) - (dj as i32);
//                         let j = j - (di as i32);
//                         if i < 0 || j < 0 || vec[i as usize][j as usize] != '#' {
//                             continue;
//                         }
//                         #[cfg(test)]
//                         println!("Reach bottom left at {i} {j}");
//                         path.push((i as usize, j as usize));
//                         #[cfg(test)]
//                         println!("{:?}", path);

//                         cnt += 1;
//                     }
//                     for l in i + 1..n {
//                         let dj = l - i;
//                         let di = k - j;
//                         #[cfg(test)]
//                         println!("di dj {di} {dj}");
//                         // Check top right
//                         let i = i + dj;
//                         let j = j + di;
//                         if i >= n || j >= n || vec[i][j] != '#' {
//                             continue;
//                         }
//                         #[cfg(test)]
//                         println!("Reach Top right at {i} {j}");
//                         path.push((i, j));
//                         // Check bottom right
//                         let i = i + di;
//                         let j = (j as i32) - (dj as i32);
//                         if i >= n || j < 0 || vec[i][j as usize] != '#' {
//                             continue;
//                         }
//                         #[cfg(test)]
//                         println!("Reach bottom right at {i} {j}");
//                         path.push((i, j as usize));
//                         // Check bottom left
//                         let i = (i as i32) - (dj as i32);
//                         let j = j - (di as i32);
//                         if i < 0 || j < 0 || vec[i as usize][j as usize] != '#' {
//                             continue;
//                         }
//                         #[cfg(test)]
//                         println!("Reach bottom left at {i} {j}");
//                         path.push((i as usize, j as usize));
//                         #[cfg(test)]
//                         println!("{:?}", path);

//                         cnt += 1;
//                     }
//                     path = vec![];
//                 }
//             }
//         }
//     }

//     #[cfg(test)]
//     println!("{:?}", cnt);

//     cnt
// }

fn part2(input: &str) -> i32 {
    // Hashset to store all # in the grid
    let mut cnt = 0;
    let mut points = Vec::<(i32, i32)>::new();
    for (i, v) in input.lines().enumerate() {
        for (j, char) in v.chars().enumerate() {
            if char == '#' {
                points.push((i as i32, j as i32));
            }
        }
    }
    // #[cfg(test)]
    // println!("{:?}", points);
    // Make group the points by their y value, make combinations of 2
    for [a, b] in points.iter().array_combinations() {
        if !(a.1 < b.1 && a.0 <= b.0) {
            continue;
        }
        let x_diff = b.1 - a.1;
        let y_diff = b.0 - a.0;
        let has_a_corner = points.contains(&(a.0 - x_diff, a.1 + y_diff));
        let has_b_corner = points.contains(&(b.0 - x_diff, b.1 + y_diff));
        #[cfg(test)]
        println!(
            "{:?} {:?} -> {:?} {:?}",
            a,
            b,
            (a.0 - y_diff, a.1 + x_diff),
            (b.0 - y_diff, b.1 + x_diff)
        );
        if has_a_corner && has_b_corner {
            cnt += 1;
        }
    }
    cnt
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
        let input3 = "..#..
.....
#...#
.....
..#..";
        let input4 = "....#..
.......
#......
.......
......#
.......
..#....";
        let input5 = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(input1), 1);
        assert_eq!(part2(input2), 1);
        assert_eq!(part2(input3), 1);
        assert_eq!(part2(input4), 1);
        assert_eq!(part2(input5), 196);
    }
}
