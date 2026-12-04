//! Test file / Structure that days follow
use crate::load_generic_input_file;
use crate::lines_from_bytes;

const DAY_PART1: &str = "4";
const DAY_PART2: &str = "4";

#[derive(Debug, PartialEq, Clone, Copy, Default)]
enum Color{
    #[default]
    None,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
// impl Color {
//     const ALL: [Color; 6] = [Color::Red, Color::Orange, Color::Yellow, Color::Green, Color::Blue, Color::Violet];
// }

#[derive(Debug, PartialEq, Clone, Default)]
struct ColorLine{
    line: Vec<Color>
}
/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let data = parse_input(input);
    let mut res = 0;
    // Itera ogni linea
    for i in 0..data.len(){
        // Caso Triviale
        let mut all_null = true;
        for j in &data[i].line{
            if j != &Color::None{ all_null = false }
        }
        if all_null{
            res += 1;
            continue;
        }
        // Se i colori sono 10 allora crea parti che hanno 1, 2, 3, 4 di dim.
        for j in 1..=data[i].line.len(){
            let mut instructions = Vec::new();
            for k in 0..j{
                instructions.push(data[i].line[k]);
            }
            let color_line = data[i].clone();
            let b = check_line_fits(&instructions, &color_line);
            if b{
                res += j;
                break;
            }
        }
    }
    return res as i32;
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_generic_input_file(DAY_PART2);
    let data = parse_input_part_2(input);
    let mut res = 0;

    for j in 1..=data.line.len(){
        let mut instructions = Vec::new();
        for k in 0..j{
            instructions.push(data.line[k]);
        }
        let color_line = &data;
        let b = check_line_fits(&instructions, &color_line);
        if b{
            res += j;
            break;
        }
    }
    return res as i32;
}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Vec<ColorLine>{
    let lines = lines_from_bytes(input);
    let mut vector = Vec::new();
    for line in lines{
        let mut v = ColorLine::default();
        for i in line{
            match i{
                b'?' => v.line.push(Color::None),
                b'r' => v.line.push(Color::Red),
                b'o' => v.line.push(Color::Orange),
                b'y' => v.line.push(Color::Yellow),
                b'g' => v.line.push(Color::Green),
                b'b' => v.line.push(Color::Blue),
                b'v' => v.line.push(Color::Violet),
                b'\n' => {},
                _ => v.line.push(Color::None),
            }
        }
        vector.push(v);
    }
    vector
}

fn parse_input_part_2(input: Vec<u8>) -> ColorLine{
    let lines = lines_from_bytes(input);
    // let mut vector = Vec::new();
    let mut v = ColorLine::default();
    for line in lines{
        for i in line{
            match i{
                b'?' => v.line.push(Color::None),
                b'r' => v.line.push(Color::Red),
                b'o' => v.line.push(Color::Orange),
                b'y' => v.line.push(Color::Yellow),
                b'g' => v.line.push(Color::Green),
                b'b' => v.line.push(Color::Blue),
                b'v' => v.line.push(Color::Violet),
                b'\n' => {},
                _ => v.line.push(Color::None),
            }
        }
    }
    v
}

fn check_line_fits(instructions: &Vec<Color>, color_line: &ColorLine) -> bool{

    for (i, c) in instructions.iter().enumerate(){
        let mut prev = c;
        for k in 1..=(color_line.line.len() / instructions.len()){
            if (i + instructions.len() * k) >= color_line.line.len() {continue}
            // Prev != Next (unless either is Color::None, in that case it doesn't really matter)
            let next = &color_line.line[i + instructions.len() * k];
            if prev != &Color::None && next != &Color::None && prev != next{
                return false;
            }
            if prev == &Color::None{
                prev = next;
            }
        }
    }

    return true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day4() {
        let input = load_generic_input_file("test_4");
        let data = parse_input(input);
        let mut res = 0;
        // Itera ogni linea
        for i in 0..data.len(){
            // Caso Triviale
            let mut all_null = true;
            for j in &data[i].line{
                if j != &Color::None{ all_null = false }
            }
            if all_null{
                res += 1;
                continue;
            }
            // Se i colori sono 10 allora crea parti che hanno 1, 2, 3, 4 di dim.
            for j in 1..=data[i].line.len(){
                let mut instructions = Vec::new();
                for k in 0..j{
                    instructions.push(data[i].line[k]);
                }
                let color_line = data[i].clone();
                let b = check_line_fits(&instructions, &color_line);
                if b{
                    dbg!(j);
                    res += j;
                    break;
                }
            }
        }
        assert_eq!(res, 16);
    }

    #[test]
    fn day4_part2() {

    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_4");
        let data = parse_input(input);
        assert_eq!(Color::Red, data[0].line[0]);
        assert_eq!(Color::None, data[1].line[0]);
        assert_eq!(Color::Violet, data[2].line[3]);


        let input = load_generic_input_file(DAY_PART1);
        let data = parse_input(input);
        assert_eq!(Color::None, data[0].line[0]);
        assert_eq!(Color::Yellow, data[5].line[1]);
        assert_eq!(Color::Red, data[6].line[7]);
    }

    #[test]
    fn check_some_fits() {
        let input = load_generic_input_file("test_4");
        let data = parse_input(input);

        let mut color_line = data[0].clone();
        let instructions = vec![Color::Red, Color::Green, Color::Blue];
        assert_eq!(true, check_line_fits(&instructions, &mut color_line));

        let instructions = vec![Color::Red, Color::Green];
        assert_eq!(false, check_line_fits(&instructions, &mut color_line));
    }

}