mod day0;
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;

use std::time;
fn main() {
    println!("Advent of code / 2026:");
    let total_time_elapsed = time::Instant::now();

    //DAY 0 (Test Day!)
    let start = time::Instant::now();
    dbg!(day0::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day0::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    //DAY 1
    let start = time::Instant::now();
    dbg!(day1::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day1::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    //DAY 2
    let start = time::Instant::now();
    dbg!(day2::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day2::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    //DAY 3
    let start = time::Instant::now();
    dbg!(day3::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day3::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    //DAY 4
    let start = time::Instant::now();
    dbg!(day4::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day4::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    //DAY 5
    let start = time::Instant::now();
    dbg!(day5::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day5::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    //DAY 6
    let start = time::Instant::now();
    dbg!(day6::solution());
    let duration = start.elapsed();
    dbg!(duration);
    let start = time::Instant::now();
    dbg!(day6::solution_part2());
    let duration = start.elapsed();
    dbg!(duration);

    dbg!(total_time_elapsed.elapsed());

}

pub fn load_input(n: i32) -> Vec<u8>{
    let x = std::fs::read(format!("./inputs/{}.txt", n.to_string()));
    if x.is_err(){
        dbg!(&x);
    }
    return x.unwrap();
}

pub fn load_generic_input_file(n: &str) -> Vec<u8>{
    let x = std::fs::read(format!("./inputs/{}.txt", n));
    if x.is_err(){
        dbg!(&x);
    }
    return x.unwrap();
}

pub fn lines_from_bytes(mut data: Vec<u8>) -> Vec<Vec<u8>> {
    let mut lines = Vec::new();

    while let Some(pos) = data[0..].iter().position(|&b| b == b'\n') {
        let end = pos;
        lines.push(data.drain(0..=end).collect());
        // No need for start = end + 1; drain adjusts remaining data
    }

    // Last line
    if !data.is_empty() {
        lines.push(data.drain(..).collect());
    }

    lines
}
pub fn lines_from_comma_separated_bytes(mut data: Vec<u8>) -> Vec<Vec<u8>> {
    let mut lines = Vec::new();

    while let Some(pos) = data[0..].iter().position(|&b| b == b',') {
        let end = pos;
        lines.push(data.drain(0..=end).collect());
        // No need for start = end + 1; drain adjusts remaining data
    }

    // Last line
    if !data.is_empty() {
        lines.push(data.drain(..).collect());
    }

    lines
}