//! Test file / Structure that days follow
use crate::load_generic_input_file;
use crate::lines_from_bytes;

pub const DAY_PART1: &str = "1";
pub const DAY_PART2: &str = "1";

#[derive(Debug, Default, PartialEq)]
struct DataStructure{
    n: i32
}

/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let data = parse_input(input);
    let mut fake_hashmap = [0;1000];
    for d in data{
        fake_hashmap[d.n as usize] += 1;
    }
    let mut m_1 = (0,0);
    let mut m_2 = (0,0);
    let mut m_3 = (0,0);
    for (i,value) in fake_hashmap.iter().enumerate(){
        if *value > m_1.1{
            m_3 = (m_2.0, m_2.1);
            m_2 = (m_1.0, m_1.1);
            m_1 = (i, *value);
        } else if *value > m_2.1{
            m_3 = (m_2.0, m_2.1);
            m_2 = (i, *value);
        }else if *value > m_3.1{
            m_3 = (i, *value);
        }
    }
    return m_1.0 as i32 * m_2.0 as i32 * m_3.0 as i32;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_generic_input_file(DAY_PART2);
    let data = parse_input(input);

    let mut fake_hashmap = [9999;1000];
    for d in data{
        fake_hashmap[d.n as usize] -= 1;
    }
    let mut m_1 = (0,0);
    let mut m_2 = (0,0);
    let mut m_3 = (0,0);
    for (i,value) in fake_hashmap.iter().enumerate(){
        if value == &9999{
            continue;
        }
        if *value > m_1.1{
            m_3 = (m_2.0, m_2.1);
            m_2 = (m_1.0, m_1.1);
            m_1 = (i, *value);
        } else if *value > m_2.1{
            m_3 = (m_2.0, m_2.1);
            m_2 = (i, *value);
        }else if *value > m_3.1{
            m_3 = (i, *value);
        }
    }
    return m_1.0 as i32 * m_2.0 as i32 * m_3.0 as i32;

}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Vec<DataStructure>{
    let lines = lines_from_bytes(input);
    let mut vector = Vec::new();
    for line in lines{
        let x: i32 = String::from_utf8(line[0..line.len()-1].to_vec()).unwrap().parse().unwrap();
        vector.push(DataStructure { n: x });
    }
    vector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day1() {
        let input = load_generic_input_file("test_1");
        let data = parse_input(input);
        let mut fake_hashmap = [0;1000];
        for d in data{
            fake_hashmap[d.n as usize] += 1;
        }
        let mut m_1 = (0,0);
        let mut m_2 = (0,0);
        let mut m_3 = (0,0);
        for (i,value) in fake_hashmap.iter().enumerate(){
            if *value > m_1.1{
                m_3 = (m_2.0, m_2.1);
                m_2 = (m_1.0, m_1.1);
                m_1 = (i, *value);
            } else if *value > m_2.1{
                m_3 = (m_2.0, m_2.1);
                m_2 = (i, *value);
            }else if *value > m_3.1{
                m_3 = (i, *value);
            }
        }

        assert_eq!(m_1.0, 57);
        assert_eq!(m_2.0, 43);
        assert_eq!(m_3.0, 76);
        assert_eq!(m_1.0 * m_2.0 * m_3.0, 186276);



    }

    #[test]
    fn day1_part2() {
        let input = load_generic_input_file("test_1");
        let data = parse_input(input);

        let mut fake_hashmap = [9999;1000];
        for d in data{
            fake_hashmap[d.n as usize] -= 1;
        }
        let mut m_1 = (0,0);
        let mut m_2 = (0,0);
        let mut m_3 = (0,0);
        for (i,value) in fake_hashmap.iter().enumerate(){
            if value == &9999{
                continue;
            }
            if *value > m_1.1{
                m_3 = (m_2.0, m_2.1);
                m_2 = (m_1.0, m_1.1);
                m_1 = (i, *value);
            } else if *value > m_2.1{
                m_3 = (m_2.0, m_2.1);
                m_2 = (i, *value);
            }else if *value > m_3.1{
                m_3 = (i, *value);
            }
        }
        dbg!(m_1);
        assert_eq!(m_1.0 + m_2.0 + m_3.0, 45 + 78 + 55);
        assert_eq!(m_1.0 * m_2.0 * m_3.0, 193050);
        // apply transformation of data


        assert!(true);
    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_1");
        let data = parse_input(input);
        assert_eq!(DataStructure{ n: 57 }, data[0]);
        assert_eq!(DataStructure{ n: 57 }, data[1]);
        assert_eq!(DataStructure{ n: 55 }, data[2]);

        let input = load_generic_input_file(DAY_PART1);
        let data = parse_input(input);
        assert_eq!(DataStructure{ n: 635 }, data[0]);
        assert_eq!(DataStructure{ n: 245 }, data[1]);
        assert_eq!(DataStructure{ n: 837 }, data[2]);

        // let input = load_generic_input_file(DAY_PART2);
        // let data = parse_input(input);
        // No transformation is needed
        // assert_eq!(DataStructure::default(), data[0]);
    }

}