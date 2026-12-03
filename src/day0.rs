//! Test file / Structure that days follow
use crate::load_generic_input_file;
use crate::lines_from_bytes;

pub const DAY_PART1: &str = "0";
pub const DAY_PART2: &str = "0";

#[derive(Debug, Default, PartialEq)]
struct DataStructure{

}

/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let _data = parse_input(input);

    return 0;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_generic_input_file(DAY_PART2);
    let _data = parse_input(input);

    return 0;
}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Vec<DataStructure>{
    let _lines = lines_from_bytes(input);
    let mut _vector = Vec::new();

    _vector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day0() {
        let input = load_generic_input_file("test_0");
        let _data = parse_input(input);

        assert!(true);

    }

    #[test]
    fn day0_part2() {
        let input = load_generic_input_file("test_0");
        let _data = parse_input(input);

        assert!(true);
    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_0");
        let _data = parse_input(input);
        // No transformation is needed
        // assert_eq!(DataStructure::default(), data[0]);
        let input = load_generic_input_file(DAY_PART1);
        let _data = parse_input(input);
        // No transformation is needed
        // assert_eq!(DataStructure::default(), data[0]);
        let input = load_generic_input_file(DAY_PART2);
        let _data = parse_input(input);
        // No transformation is needed
        // assert_eq!(DataStructure::default(), data[0]);
    }
//
//     #[test]
//     fn any_test_i_need(){
//         assert!(true);
//     }
//     #[test]
//     fn test_the_tests(){assert!(true)}
//     #[test]
//     fn test_the_tests_wrong(){assert_ne!(1,0)}
}