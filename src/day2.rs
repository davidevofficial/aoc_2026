//! Test file / Structure that days follow
use crate::load_generic_input_file;
use crate::lines_from_bytes;

pub const DAY_PART1: &str = "2";
pub const DAY_PART2: &str = "2";

#[derive(Debug, PartialEq, Clone, Copy)]
enum Color{
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let data = parse_input(input);

    let mut head = Color::Red;
    let mut travel = 0;

    for d in data{
        if d.clone() as i32 <= head.clone() as i32{
            travel +=  6 - (head.clone() as i32 - d.clone() as i32);
        }else{
            travel += d.clone() as i32 - head.clone() as i32
        }
        head = d.clone();
    }
    return travel;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_generic_input_file(DAY_PART2);
    let data = parse_input(input);
    let mut count_colors = [0,0,0,0,0,0];
    for d in data{
        count_colors[d as usize] += 1;
    }
    let mut res = 0;
    let mut temp = 0;
    res += count_colors[0] * 6;
    for i in 1..6{
        if count_colors[6-i] != 0{
            res += 5;
            res += temp;
            temp = 0;
            res += (count_colors[6-i] - 1) * 6;
        }
        if count_colors[6-i] == 0{
            temp -= 1;
        }

    }
    return res;

}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Vec<Color>{
    let lines = lines_from_bytes(input);
    let mut vector = Vec::new();
    for line in lines{
        for i in line{
            match i{
                b'r' => vector.push(Color::Red),
                b'o' => vector.push(Color::Orange),
                b'y' => vector.push(Color::Yellow),
                b'g' => vector.push(Color::Green),
                b'b' => vector.push(Color::Blue),
                b'v' => vector.push(Color::Violet),
                b'\n' => {},
                _ => vector.push(Color::Red),
            }
        }
    }
    vector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day2() {
        let input = load_generic_input_file("test_2_0");
        let data = parse_input(input);

        let mut head = Color::Red;
        let mut travel = 0;

        for d in data{
            if d.clone() as i32 <= head.clone() as i32{
                travel +=  6 - (head.clone() as i32 - d.clone() as i32);
            }else{
                travel += d.clone() as i32 - head.clone() as i32
            }
            head = d.clone();
        }
        assert_eq!(travel, 11)
    }

    #[test]
    fn day2_part2() {
        let input = load_generic_input_file("test_2_1");
        let data = parse_input(input);
        let mut count_colors = [0,0,0,0,0,0];
        for d in data{
            count_colors[d as usize] += 1;
        }
        // Actually, there was no green in my 2.txt but I'll make it flexible anyways
        let mut res = 0;
        let mut temp = 0;
        res += count_colors[0] * 6;
        for i in 1..6{
            if count_colors[6-i] != 0{
                res += 5;
                res += temp;
                temp = 0;
                res += (count_colors[6-i] - 1) * 6;
            }
            if count_colors[6-i] == 0{
                temp -= 1;
            }

        }


        assert_eq!(res, 33);

    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_2_0");
        let data = parse_input(input);
        assert_eq!(Color::Red, data[0]);
        assert_eq!(Color::Orange, data[1]);
        assert_eq!(Color::Yellow, data[2]);

        let input = load_generic_input_file(DAY_PART1);
        let data = parse_input(input);
        assert_eq!(Color::Orange, data[0]);
        assert_eq!(Color::Orange, data[1]);
        assert_eq!(Color::Yellow, data[2]);
    }

}