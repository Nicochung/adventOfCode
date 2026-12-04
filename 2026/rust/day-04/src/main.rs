#[cfg(test)]
use std::println;
use std::todo;

fn main() {
    let input1 = include_str!("input.txt");
    let input2 = include_str!("input.txt");
    println!("{}", part1(input1));
    println!("{}", part2(input2));
}

// Colors
// "roygbv"

fn part1(input: &str) -> i32 {
    let sum = input
        .lines()
        .map(|barcode| {
            let len = barcode.len();
            // Start from size 1, split the string in to size bucket
            // e.g. size 3 o??v???y -> [o??, v??, ??y]
            // Compare from first group to end, if non ? meet ?, non ? will replace ? for next round comparison
            // e.g. size 2 o??v???y -> [o?, ?v, ??, ?y] -> [ov, ??, ?y] -> [ov, ?y] -> conflict increase size
            // If conflict, increase size
            // If remaining string can't from full size, fill with ?, or just dont do compare, as it doesn't matter
            // e.g. size 5 o??v???y -> [o??v?, ??y__]
            for window in 1..=len {
                let (left, right) = barcode.split_at(window);
                let mut cur: Vec<char> = left.chars().collect();
                // Index to see which position of cur to update
                let mut i = 0;
                let mut valid = true;
                for char in right.chars() {
                    if cur[i] == '?' && char != '?' {
                        cur[i] = char;
                    }
                    if cur[i] != '?' && char != '?' && cur[i] != char {
                        valid = false;
                        break;
                    }
                    // mod by window to loop back
                    i = (i + 1) % window;
                }
                if valid {
                    return window as i32;
                }
            }
            barcode.len() as i32
        })
        .sum();
    sum
}

fn part2(input: &str) -> i32 {
    let barcode = input.lines().collect::<String>();

    let len = barcode.len();
    // Start from size 1, split the string in to size bucket
    // Compare from first group to end, if non ? meet ?, non ? will replace ? for next round comparison
    // e.g. size 2 o??v???y -> [o?, ?v, ??, ?y] -> [ov, ??, ?y] -> [ov, ?y] -> conflict increase size
    // If remaining string can't from full size, fill with ?, or just dont do compare, as it doesn't matter
    // e.g. size 3 o??v???y -> [o??, v??, ?y_]
    // e.g. size 5 o??v???y -> [o??v?, ??y__]
    for window in 1..=len {
        let (left, right) = barcode.split_at(window);
        let mut cur: Vec<char> = left.chars().collect();
        // Index to see which position of cur to update
        let mut i = 0;
        let mut valid = true;
        for char in right.chars() {
            if cur[i] == '?' && char != '?' {
                cur[i] = char;
            }
            if cur[i] != '?' && char != '?' && cur[i] != char {
                valid = false;
                break;
            }
            // mod by window to loop back
            i = (i + 1) % window;
        }
        if valid {
            return window as i32;
        }
    }
    barcode.len() as i32
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn part1_example() {
        let input1 = "rgbrgbrgbr";
        let input2 = "?rv";
        let input3 = "o??v???y";
        let input4 = "??bg?v??";
        let input5 = "??b?????";
        let input6 = "???";
        assert_eq!(part1(input1), 3);
        assert_eq!(part1(input2), 2);
        assert_eq!(part1(input3), 5);
        assert_eq!(part1(input4), 4);
        assert_eq!(part1(input5), 1);
        assert_eq!(part1(input6), 1);
    }

    #[test]
    fn part2_example() {
        let input1 = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(input1), 16);
    }
}
