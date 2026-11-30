//! Test file / Structure that days follow
use crate::load_input;
use crate::load_generic_input_file;
use crate::lines_from_bytes;

pub const DAY_PART1: i32 = 0;
pub const DAY_PART2: i32 = 0;

#[derive(Debug, Default, PartialEq)]
struct DataStructure{

}

/// solution to the problem
pub fn solution() -> i32{
    let input = load_input(DAY_PART1);
    let data = parse_input(input);

    //Checking if it parses the file correctly
    // assert_eq!(DataStructure::default(), data[0]);
    // assert_eq!(DataStructure::default(), data[1]);
    // assert_eq!(DataStructure::default(), data[2]);

    return 0;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_input(DAY_PART2);
    let data = parse_input(input);

    //Checking if it parses the file correctly
    // assert_eq!(DataStructure::default(), data[0]);
    // assert_eq!(DataStructure::default(), data[1]);
    // assert_eq!(DataStructure::default(), data[2]);

    return 0;
}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Vec<DataStructure>{
    let lines = lines_from_bytes(input);
    let mut vector = Vec::new();
    vector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day0() {
        let input = load_generic_input_file("test_0");
        let data = parse_input(input);

        // apply transformation of data

        assert!(true);

    }

    #[test]
    fn day0_part2() {
        let input = load_generic_input_file("test_0");
        let data = parse_input(input);

        // apply transformation of data


        assert!(true);
    }
    #[test]
    fn any_test_i_need(){
        assert!(true);
    }
    #[test]
    fn test_the_tests(){assert!(true)}
    #[test]
    fn test_the_tests_wrong(){assert_ne!(1,0)}
}