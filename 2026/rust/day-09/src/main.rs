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

fn part1(input: &str) -> usize {
    let mut grid = convert_board(input);
    repair_board(&mut grid);
    cal_print_time(&grid)
}

fn part2(input: &str) -> i32 {
    todo!()
}

fn convert_board(input: &str) -> Vec<Vec<char>> {
    let mut grid = vec![];
    input.lines().for_each(|v| grid.push(v.chars().collect()));
    grid
}

fn cal_print_time(grid: &Vec<Vec<char>>) -> usize {
    // Base time
    // | takes 2 microseconds
    // - takes 3 microseconds
    // F takes 5 microseconds
    // 7 takes 7 microseconds
    // L takes 11 microseconds
    // J takes 13 microseconds

    // Total = base time * position factor
    // The position factor starts at 1; it goes up by 1 for each tile between this tile and the top edge of the board, and it goes up by 1000 for each tile between this tile and the left edge of the board.
    let m = grid.len();
    let n = grid[0].len();
    let mut time = 0;
    for i in 0..m {
        for j in 0..n {
            let char = grid[i][j];
            let base_time = match char {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            let position_factor = 1 + i + j * 1000;
            let sum = base_time * position_factor;
            time += sum;
        }
    }
    time
}

fn repair_board(grid: &mut Vec<Vec<char>>) {
    let m = grid.len();
    let n = grid[0].len();
    loop {
        let mut board_changed = false;
        for i in 0..m {
            for j in 0..n {
                let char = grid[i][j];
                // Only damaged trace '.' can be replaced
                if char != '.' {
                    continue;
                }
                // All possible combination 8 * 8 * 8 * 8 => 2^12 => 4096
                let top = if i == 0 { '#' } else { grid[i - 1][j] };
                let bottom = if i == n - 1 { '#' } else { grid[i + 1][j] };
                let left = if j == 0 { '#' } else { grid[i][j - 1] };
                let right = if j == n - 1 { '#' } else { grid[i][j + 1] };
                #[cfg(test)]
                println!("{} {} {} {}", top, bottom, left, right)
            }
        }
        // If no change
        if !board_changed {
            break;
        }
    }
    ()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn print_time_test() {
        let input1 = "F-7
|#|
L-J";

        let input2 = "F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

        let input3 = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

        assert_eq!(
            convert_board(input1),
            [['F', '-', '7'], ['|', '#', '|'], ['L', '-', 'J']]
        );
        assert_eq!(cal_print_time(&convert_board(input1)), 50104);
        assert_eq!(cal_print_time(&convert_board(input2)), 1853455);
        assert_eq!(cal_print_time(&convert_board(input3)), 290521);
    }

    #[test]
    fn part1_example() {
        let input1 = "...#..
......
F...F.
L..7..
......
...#..";

        let input2 = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(part1(input1), 290521);
        assert_eq!(part1(input2), 1853455);
    }
}
