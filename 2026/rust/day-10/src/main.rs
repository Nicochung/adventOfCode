use core::panic;
#[cfg(test)]
use std::println;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::format,
    format,
    ops::Add,
    todo,
};

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{:?}", part1(input1));
    println!("{:?}", part2(input2));
}

struct QueueItem {
    i: usize,
    j: usize,
    step: usize,
}

fn solve_part1_region(mut grid: Vec<Vec<char>>) -> usize {
    let m = grid.len();
    let n = grid[0].len();
    // BFS
    // i, j , distance
    let mut queue: VecDeque<QueueItem> = VecDeque::new();
    let mut ans = 0;
    // grid
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '@' {
                queue.push_back(QueueItem { i, j, step: 0 });
            }
        }
    }
    while !queue.is_empty() {
        let QueueItem { i, j, step } = queue.pop_front().unwrap();
        match grid[i][j] {
            'S' => {
                #[cfg(test)]
                println!("S at ({} {}) {}", i, j, step);
                ans += step;
            }
            '.' | '@' => {
                // Discover 4 dirs
                [[0, 1], [0, -1], [1, 0], [-1, 0]]
                    .iter()
                    .for_each(|[x, y]| {
                        let new_i = (i as isize).add(x);
                        let new_j = (j as isize).add(y);
                        if new_i < 0 || new_i >= m as isize || new_j < 0 || new_j >= n as isize {
                            return;
                        }
                        queue.push_back(QueueItem {
                            i: new_i as usize,
                            j: new_j as usize,
                            step: step + 1,
                        });
                    });
                // Mark grid as used
                grid[i][j] = '-';
            }
            _ => {}
        }
    }
    #[cfg(test)]
    for i in 0..m {
        println!("{:?}", grid[i]);
    }

    ans
}

fn part1(input: &str) -> String {
    let mut grids: Vec<Vec<Vec<char>>> = vec![];
    let mut grid: Vec<Vec<char>> = vec![];
    input.lines().for_each(|v| {
        #[cfg(test)]
        println!("v: {:?}", v);
        if v.is_empty() {
            grids.push(grid.clone());
            grid.clear();
        } else {
            grid.push(v.chars().collect())
        }
    });
    grids.push(grid.clone());
    #[cfg(test)]
    println!("grid len: {:?}", grids.len());
    let mut ans = 1;
    grids.iter().for_each(|grid| {
        ans *= solve_part1_region(grid.clone());
    });
    ans.to_string()
}

#[derive(Copy, Clone)]
struct RobotPosition {
    i: usize,
    j: usize,
}

struct QueueItem2 {
    encoded_robots_pos: String,
    step: usize,
    instruction: String,
}

fn validate_robots_position(robots: &Vec<RobotPosition>, grid: &Vec<Vec<char>>) -> bool {
    robots
        .iter()
        .all(|RobotPosition { i, j, .. }| grid[*i][*j] == 'S')
}

fn encode_robots_position(robots: &Vec<RobotPosition>) -> String {
    robots
        .iter()
        .map(|RobotPosition { i, j }| format!("{}-{}", i, j))
        .collect::<Vec<_>>()
        .join(",")
}

fn decode_robots_position(encoded_pos: &str) -> Vec<RobotPosition> {
    encoded_pos
        .split(",")
        .map(|v| {
            let mut robot = v.split("-");
            // 0 is i, 1 is j
            let i = robot.next().unwrap().parse::<usize>().unwrap();
            let j = robot.next().unwrap().parse::<usize>().unwrap();
            RobotPosition { i, j }
        })
        .collect()
}

fn solve_part2_region(mut grid: Vec<Vec<char>>) -> usize {
    let m = grid.len();
    let n = grid[0].len();
    // BFS
    // i, j , distance
    // grid
    let mut robots_pos: Vec<String> = vec![];
    for i in 0..m {
        for j in 0..n {
            if grid[i][j] == '@' {
                robots_pos.push(format!("{}-{}-F", i, j));
            }
        }
    }
    let mut queue: VecDeque<QueueItem2> = VecDeque::new();
    // Encode all robots position info into string

    let init_robot_pos = robots_pos.join(",");
    let mut exist_combinations = HashSet::<String>::new();
    queue.push_back(QueueItem2 {
        encoded_robots_pos: init_robot_pos,
        step: 0,
        instruction: "".to_string(),
    });

    while !queue.is_empty() {
        let QueueItem2 {
            encoded_robots_pos,
            step,
            instruction,
        } = queue.pop_front().unwrap();

        // Avoid duplicate
        if exist_combinations.contains(&encoded_robots_pos) {
            continue;
        }
        exist_combinations.insert(encoded_robots_pos.clone());
        // Decode all to get all robot pos
        let robots_pos = decode_robots_position(&encoded_robots_pos);
        // Found valid
        if validate_robots_position(&robots_pos, &grid) {
            #[cfg(test)]
            println!(
                "Step:{step} Encode: {:?} instruction {:?} ",
                encoded_robots_pos, instruction
            );
            return step;
        }

        // Discover 4 dir RLDU
        [[0, 1], [0, -1], [1, 0], [-1, 0]]
            .iter()
            .for_each(|[x, y]| {
                // Update each robot
                let cloned_robots_pos = robots_pos.iter().clone();
                let cloned_robots_pos = cloned_robots_pos
                    .map(|v: &RobotPosition| {
                        let RobotPosition { i, j } = v;
                        let new_i = (*i as isize).add(x);
                        let new_j = (*j as isize).add(y);
                        if new_i < 0 || new_i >= m as isize || new_j < 0 || new_j >= n as isize {
                            return RobotPosition { i: *i, j: *j };
                        }
                        match grid[new_i as usize][new_j as usize] {
                            'S' | '.' | '@' => RobotPosition {
                                i: new_i as usize,
                                j: new_j as usize,
                            },
                            _ => RobotPosition { i: *i, j: *j },
                        }
                    })
                    .collect::<Vec<RobotPosition>>();
                let dir = match [x, y] {
                    [0, 1] => "R",
                    [0, -1] => "L",
                    [1, 0] => "D",
                    [-1, 0] => "U",
                    _ => "",
                };

                queue.push_back(QueueItem2 {
                    encoded_robots_pos: encode_robots_position(&cloned_robots_pos),
                    step: step + 1,
                    instruction: format!("{}{}", instruction, dir),
                });
            });
    }
    // ans
    // panic!("Invalid Implementation: Answer must be found before")
    0
}

fn part2(input: &str) -> String {
    let mut grids: Vec<Vec<Vec<char>>> = vec![];
    let mut grid: Vec<Vec<char>> = vec![];
    input.lines().for_each(|v| {
        #[cfg(test)]
        println!("v: {:?}", v);
        if v.is_empty() {
            grids.push(grid.clone());
            grid.clear();
        } else {
            grid.push(v.chars().collect())
        }
    });
    grids.push(grid.clone());
    #[cfg(test)]
    println!("grid len: {:?}", grids.len());
    let mut ans = 1;
    grids.iter().for_each(|grid| {
        ans *= solve_part2_region(grid.clone());
    });
    ans.to_string()
}

fn convert_board(input: &str) -> Vec<Vec<char>> {
    let mut grid = vec![];
    input.lines().for_each(|v| grid.push(v.chars().collect()));
    grid
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn solve_part1_region_example() {
        let input1 = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let input2 = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";
        let input3 = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!(solve_part1_region(convert_board(input1)), 28);
        assert_eq!(solve_part1_region(convert_board(input2)), 36);
        assert_eq!(solve_part1_region(convert_board(input3)), 48);
    }

    #[test]
    fn part1_example() {
        let input1 = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!(part1(input1), "48384");
    }

    #[test]
    fn solve_part2_region_example() {
        let input1 = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let input2 = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";
        let input3 = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!(solve_part2_region(convert_board(input1)), 21);
        assert_eq!(solve_part2_region(convert_board(input2)), 16);
        assert_eq!(solve_part2_region(convert_board(input3)), 34);
    }

    #[test]
    fn part2_example() {
        let input1 = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!(part2(input1), "11424");
    }
}
