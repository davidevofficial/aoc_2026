//! Test file / Structure that days follow
use crate::load_generic_input_file;
use crate::lines_from_bytes;

pub const DAY_PART1: &str = "3";
pub const DAY_PART2: &str = "3";

#[derive(Debug, PartialEq, Clone, Default)]
struct Matrix{
    mat: Vec<Vec<bool>>
}

/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let data = parse_input(input);
    let mut res = 0;
    let size_r = data.mat.len();
    let size_c = data.mat[0].len();
    for i in 0..size_r - 1{
        for j in 0..size_c - 1{
            for k in 1..size_c - j{
                if i + k >= size_r{
                    continue;
                }
                if data.mat[i][j] && data.mat[i][j+k] && data.mat[i+k][j+k] && data.mat[i+k][j]{
                    res += 1;
                }
            }

        }
    }
    return res;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_generic_input_file(DAY_PART2);
    let data = parse_input(input);
    let mut res = 0;
    let size_r = data.mat.len();
    let size_c = data.mat[0].len();
    for i in 0..size_r - 1{
        for j in 0..size_c - 1{
            for k in 1..size_c - j{
                if i + k >= size_r{
                    continue;
                }
                for k2 in 0..k{
                    if data.mat[i][j+k2] && data.mat[i+k2][j+k] && data.mat[i+k][j+k-k2] && data.mat[i+k-k2][j]{
                        res += 1;
                    }
                }
            }

        }
    }
    return res;

}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Matrix{
    let lines = lines_from_bytes(input);
    let mut mat = Matrix::default();
    let mut i = 0;
    for r in lines{
        mat.mat.push(Vec::new());
        for c in r{
            if c == b'.'{
                mat.mat[i].push(false);
            }
            if c == b'#'{
                mat.mat[i].push(true);
            }
        }
        i += 1;
    }
    mat
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day3() {
        let input = load_generic_input_file("test_3_0");
        let data = parse_input(input);
        let mut res = 0;
        let size_r = data.mat.len();
        let size_c = data.mat[0].len();
        for i in 0..size_r - 1{
            for j in 0..size_c - 1{
                for k in 1..size_c - j{
                    if i + k >= size_r{
                        continue;
                    }
                    if data.mat[i][j] && data.mat[i][j+k] && data.mat[i+k][j+k] && data.mat[i+k][j]{
                        res += 1;
                    }
                }

            }
        }

        assert_eq!(res, 1);
        let input = load_generic_input_file("test_3_10");
        let data = parse_input(input);
        let mut res = 0;
        let size_r = data.mat.len();
        let size_c = data.mat[0].len();
        for i in 0..size_r - 1{
            for j in 0..size_c - 1{
                for k in 1..size_c - j{
                    if i + k >= size_r{
                        continue;
                    }
                    if data.mat[i][j] && data.mat[i][j+k] && data.mat[i+k][j+k] && data.mat[i+k][j]{
                        res += 1;
                    }
                }

            }
        }

        assert_eq!(res, 30);
    }

    #[test]
    fn day3_part2() {
        let input = load_generic_input_file("test_3_6");
        let data = parse_input(input);
        let mut res = 0;
        let size_r = data.mat.len();
        let size_c = data.mat[0].len();
        for i in 0..size_r - 1{
            for j in 0..size_c - 1{
                for k in 1..size_c{
                    for k2 in 0..k{
                        if  i >= size_r || i + k >= size_r || i + k >= size_r || i + k2 >= size_r || i + k - k2 >= size_r{
                            continue;
                        }
                        if j >= size_c || j + k >= size_c || j + k2 >= size_c || j + k - k2 >= size_c{
                            continue;
                        }
                        if data.mat[i][j+k2] && data.mat[i+k2][j+k] && data.mat[i+k][j+k-k2] && data.mat[i+k-k2][j]{
                            res += 1;
                        }
                    }
                }

            }
        }
        assert_eq!(res, 6);
        let input = load_generic_input_file("test_3_10_bis");
        let data = parse_input(input);
        let mut res = 0;
        let size_r = data.mat.len();
        let size_c = data.mat[0].len();
        for i in 0..size_r - 1{
            for j in 0..size_c - 1{
                for k in 1..size_c - j{
                    if i + k >= size_r{
                        continue;
                    }
                    for k2 in 0..k{
                        if data.mat[i][j+k2] && data.mat[i+k2][j+k] && data.mat[i+k][j+k-k2] && data.mat[i+k-k2][j]{
                            dbg!(i, j, k, k2);
                            dbg!(data.mat[i][j+k2], data.mat[i+k2][j+k], data.mat[i+k][j+k-k2], data.mat[i+k-k2][j]);
                            res += 1;
                        }
                    }
                }

            }
        }
        assert_eq!(res, 196);


    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_3_0");
        let data = parse_input(input);
        assert_eq!(true, data.mat[0][0]);
        assert_eq!(true, data.mat[0][4]);
        assert_eq!(false, data.mat[1][1]);

        let input = load_generic_input_file(DAY_PART1);
        let data = parse_input(input);
        assert_eq!(false, data.mat[0][0]);
        assert_eq!(false, data.mat[0][4]);
        assert_eq!(false, data.mat[1][1]);
    }

}