use crate::load_generic_input_file;
use crate::lines_from_bytes;

const DAY_PART1: &str = "6";
const DAY_PART2: &str = "6";

#[derive(Debug, PartialEq, Clone, Default)]
struct Connections{
    connections: Vec<Vec<usize>>,
    active: Vec<bool>,
}

#[derive(Debug, PartialEq, Clone, Default)]
struct Position{
    distance: Vec<usize>,
}

/// Part 1: peel the grid layer by layer until one light is left (the middle one)
fn find_middle(data: &mut Connections) -> usize{
    loop {
        let mut to_remove = Vec::new();
        for (i, c) in data.connections.iter().enumerate(){
            let mut active_connections = 0;
            for a in c{
                if data.active[*a]{
                    active_connections += 1;
                }
            }
            if active_connections < 4{
                to_remove.push(i);
            }
        }
        for i in to_remove{
            data.active[i] = false;
        }
        let active = data.active.iter().filter(|j| **j).count();
        if active == 1{break}
    }
    let mut res = 0;
    for (i, j) in data.active.iter().enumerate(){
        if *j{res = i}
    }
    res
}

/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let mut data = parse_input(input);
    find_middle(&mut data) as i32
}

fn update_distance(corner_n: usize, conn: &Connections, current_distance: usize, positions: &mut Vec<Position>, visited: &mut Vec<bool>, to_visit: Vec<usize>){
    let to_visit_clone = to_visit.clone();
    let mut to_visit = Vec::new();
    for c in to_visit_clone{
        if !visited[c]{
            visited[c] = true;
            positions[c].distance[corner_n] = current_distance + 1;
            for connection in &conn.connections[c]{
                if visited[*connection] == false{
                    to_visit.push(*connection);
                }
            }
        }
    }
    if to_visit.len() > 0{
        update_distance(corner_n, conn, current_distance + 1, positions, visited, to_visit);
    }
}

/// Converts the distances of a light to the 4 corners into grid coordinates (x, y).
/// Corner 0 is the origin A, `b` and `dd` are the indices of its two neighbouring
/// corners and `l` is the distance between A and each of them (N - 1).
fn grid_coords(d: &Vec<usize>, b: usize, dd: usize, l: usize) -> (f64, f64) {
    let x = (d[0] as f64 - d[b] as f64 + l as f64) / 2.0;
    let y = (d[0] as f64 - d[dd] as f64 + l as f64) / 2.0;
    (x, y)
}

/// Given the grid coordinates of lights 1, 2, 3 and of a target light, finds the
/// rotation/flip/scale/shift that puts 1, 2, 3 at the required places and
/// returns the real coordinates of the target.
fn solve(g1: (f64, f64), g2: (f64, f64), g3: (f64, f64), g: (f64, f64)) -> (f64, f64) {
    let p1 = (47.0, 30.0);
    let p2 = (29.0, 59.0);
    let p3 = (56.0, 35.0);
    for sigma in [1.0_f64, -1.0_f64] {
        let (dx, dy) = (p2.0 - p1.0, p2.1 - p1.1);
        let c = g2.0 - g1.0;
        let e = sigma * (g2.1 - g1.1);
        let a = (dx * c + dy * e) / (c * c + e * e);
        let b = (dy * c - dx * e) / (c * c + e * e);
        let map = |q: (f64, f64)| (
            p1.0 + (q.0 - g1.0) * a + (q.1 - g1.1) * sigma * (-b),
            p1.1 + (q.0 - g1.0) * b + (q.1 - g1.1) * sigma * a,
        );
        let r3 = map(g3);
        if (r3.0 - p3.0).abs() < 1e-3 && (r3.1 - p3.1).abs() < 1e-3 {
            return map(g);
        }
    }
    panic!("no orientation matches");
}

/// solution to the problem / part2
pub fn solution_part2() -> i32{
    let input = load_generic_input_file(DAY_PART2);
    let conn = parse_input(input);

    // The 4 corners are the lights with exactly 2 connections
    let mut corners = Vec::new();
    for (i, c) in conn.connections.iter().enumerate(){
        if c.len() == 2{
            corners.push(i);
        }
    }
    assert_eq!(corners.len(), 4, "expected exactly 4 corners");

    // distance[i] = number of steps from corner i
    let mut positions = Vec::new();
    for _i in 0..3000{
        positions.push(Position{distance: vec![0, 0, 0, 0]});
    }

    for (i, n) in corners.iter().enumerate(){
        let mut visited = vec![false; 3000];
        visited[*n] = true; // otherwise the BFS walks back onto the corner
        positions[*n].distance[i] = 0;
        let to_visit: Vec<usize> = conn.connections[*n].clone();
        update_distance(i, &conn, 0, &mut positions, &mut visited, to_visit);
    }

    // distances from corner 0 (A) to the other corners
    let da: Vec<usize> = (0..4).map(|i| positions[corners[i]].distance[0]).collect();

    // the two closest of the other corners are A's neighbours
    let mut others: Vec<usize> = vec![1, 2, 3];
    others.sort_by_key(|&i| da[i]);
    let b = others[0];
    let dd = others[1];
    let l = da[b]; // = N - 1

    let g1 = grid_coords(&positions[1].distance, b, dd, l);
    let g2 = grid_coords(&positions[2].distance, b, dd, l);
    let g3 = grid_coords(&positions[3].distance, b, dd, l);
    let g  = grid_coords(&positions[2026].distance, b, dd, l);

    dbg!(l, g1, g2, g3, g);

    let (x, y) = solve(g1, g2, g3, g);
    println!("answer: {},{}", x.round(), y.round());

    0
}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Connections{
    let lines = lines_from_bytes(input);
    let mut conn = Connections{connections: Vec::new(), active: Vec::new()};
    for _i in 0..3000{conn.connections.push(Vec::new());conn.active.push(true)}

    for line in lines{
        let copied_line = line.clone();
        let ignore_eof: Vec<&[u8]> = copied_line.split(|x| *x == b'\n').collect();
        let parts: Vec<&[u8]> = ignore_eof[0].split(|x| *x == b'-').collect();
        let main_number: usize = String::from_utf8(parts[0].to_vec()).unwrap().parse().unwrap();
        let after_parts: Vec<&[u8]> = parts[1].split(|x| *x == b',').collect();
        let mut other_connections: Vec<usize> = Vec::new();
        for p in after_parts{
            let x = String::from_utf8(p.to_vec()).unwrap().parse().unwrap();
            other_connections.push(x);
        }
        for o in other_connections{
            conn.connections[main_number].push(o);
            conn.connections[o].push(main_number);
        }
    }

    conn
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day6() {
        let input = load_generic_input_file("test_6");
        let mut data = parse_input(input);
        assert_eq!(find_middle(&mut data), 6);
    }

    /// Example from the puzzle: 1 at 11,20, 2 at 10,22, 3 at 12,20 -> 7 at 12,22.
    /// Uses the same maths as `solve` but with the example's coordinates.
    #[test]
    fn grid_mapping_example() {
        // grid coordinates of the example (corner 4 as origin, x to the right, y down):
        // 4--9--2   y=0
        // 1--6--5   y=1
        // 3--8--7   y=2
        let g1 = (0.0, 1.0);
        let g2 = (2.0, 0.0);
        let g3 = (0.0, 2.0);
        let g7 = (2.0, 2.0);
        let p1 = (11.0, 20.0);
        let p2 = (10.0, 22.0);
        let p3 = (12.0, 20.0);
        let mut found = None;
        for sigma in [1.0_f64, -1.0_f64] {
            let (dx, dy) = (p2.0 - p1.0, p2.1 - p1.1);
            let c = g2.0 - g1.0;
            let e = sigma * (g2.1 - g1.1);
            let a = (dx * c + dy * e) / (c * c + e * e);
            let b = (dy * c - dx * e) / (c * c + e * e);
            let map = |q: (f64, f64)| (
                p1.0 + (q.0 - g1.0) * a + (q.1 - g1.1) * sigma * (-b),
                p1.1 + (q.0 - g1.0) * b + (q.1 - g1.1) * sigma * a,
            );
            let r3 = map(g3);
            if (r3.0 - p3.0).abs() < 1e-3 && (r3.1 - p3.1).abs() < 1e-3 {
                found = Some(map(g7));
            }
        }
        let r = found.expect("no orientation matches");
        assert!((r.0 - 12.0).abs() < 1e-3 && (r.1 - 22.0).abs() < 1e-3);
    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_6");
        let data = parse_input(input);
        assert_eq!(vec![8, 5], data.connections[7]);
        assert_eq!(vec![9, 8, 1, 5], data.connections[6]);

        let input = load_generic_input_file(DAY_PART1);
        let data = parse_input(input);
        assert_eq!(4, data.connections[1234].len());
    }
}