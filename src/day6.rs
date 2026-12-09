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

/// solution to the problem
pub fn solution() -> i32{
    let input = load_generic_input_file(DAY_PART1);
    let mut data = parse_input(input);
    let mut res = 0;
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
                // data.active[i] = false;
            }
        }
        for i in to_remove{
            data.active[i] = false;
        }
        let mut active = 0;
        for j in &data.active{
            if *j{
                active += 1;
            }
        }
        if active == 1{break}
    }

    for (i,j) in data.active.iter().enumerate(){
        if *j{res = i}
    }
    return res as i32;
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
    // dbg!(to_visit.len());
    if to_visit.len() > 0{
        update_distance(corner_n, conn,current_distance + 1, positions, visited, to_visit);
    }
}
fn solve(g1:(f64,f64), g2:(f64,f64), g3:(f64,f64), g:(f64,f64)) -> (f64,f64) {
    let p1=(47.0,30.0); let p2=(29.0,59.0); let p3=(56.0,35.0);
    for sigma in [1.0, -1.0] {
        let (dx,dy)=(p2.0-p1.0, p2.1-p1.1);
        let c=g2.0-g1.0; let e=sigma*(g2.1-g1.1);
        let a=(dx*c+dy*e)/(c*c+e*e);
        let b=(dy*c-dx*e)/(c*c+e*e);
        let map=|q:(f64,f64)| (
            p1.0+(q.0-g1.0)*a+(q.1-g1.1)*sigma*(-b),
            p1.1+(q.0-g1.0)*b+(q.1-g1.1)*sigma*a);
        let r3=map(g3);
        if (r3.0-p3.0).abs()<1e-6 && (r3.1-p3.1).abs()<1e-6 {
            return map(g);
        }
    }
    panic!("no orientation matches");
}
/// solution to the problem / part2
pub fn solution_part2() -> i32{

    let coord_1 = (47, 30);
    let coord_2 = (29, 59);
    let coord_3 = (56, 35);

    let input = load_generic_input_file(DAY_PART2);
    let mut data = parse_input(input);
    let mut res = 0;

    let mut corners = Vec::new();
    for (i, c) in data.connections.iter().enumerate(){
        if c.len() == 2{
            corners.push(i);
        }
    }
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
        let mut active = 0;
        for j in &data.active{
            if *j{
                active += 1;
            }
        }
        if active == 1{break}
    }

    for (i,j) in data.active.iter().enumerate(){
        if *j{res = i}
    }

    // Create a position for all points
    let mut positions = Vec::new();
    for _i in 0..3000{
        positions.push(Position{distance: vec![0,0,0,0]});
    }

    // Unmutable data
    let conn = data;

    for (i, n) in corners.iter().enumerate(){
        let mut visited = Vec::new();
        for _i in 0..3000{
            visited.push(false);
        }
        positions[*n].distance[i] = 0;
        let mut to_visit = Vec::new();
        for c in &conn.connections[*n]{
            to_visit.push(*c);
        }
        visited[*n] = true;
        update_distance(i, &conn, 0, &mut positions, &mut visited, to_visit);
    }
    dbg!(&conn.connections[2026], &positions[2026].distance);
    let mut complementi = [0, 0, 0, 0];
    let mut diagonale_principale = (0_usize,0_usize);
    let mut diagonale_secondaria = (0_usize,0_usize);

    // 2026 is not garuanteed to not be the center but I do not care
    if &positions[2026].distance[0] + &positions[2026].distance[1] == &positions[2026].distance[2] + &positions[2026].distance[3]{
        complementi = [1, 0, 3, 2];
    }
    if &positions[2026].distance[0] + &positions[2026].distance[2] == &positions[2026].distance[1] + &positions[2026].distance[3]{
        complementi = [2, 3, 0, 1];
        diagonale_principale = (0,2);
        diagonale_secondaria = (1,3);
    }
    if &positions[2026].distance[0] + &positions[2026].distance[3] == &positions[2026].distance[1] + &positions[2026].distance[2]{
        complementi = [3, 2, 1, 0];
        diagonale_principale = (0,3);
        diagonale_secondaria = (1,2);
    }
    // Given the problem we know that the closest to the top left is the point number 2
    for corner in 0..4{
        let mut is_min = true;
        for j in 0..3{
            if positions[j].distance[corner] > positions[2].distance[corner]{
                is_min = false;
            }
        }
        if is_min{
            diagonale_principale.0 = corner;
            diagonale_principale.1 = complementi[diagonale_principale.0];
        }
    }
    // Given the problem we know that the closest to the bottom left is the point number 1
    for corner in 0..4{
        let mut is_min = true;
        for j in 0..3{
            if positions[j].distance[corner] > positions[1].distance[corner]{
                is_min = false;
            }
        }
        if is_min{
            diagonale_secondaria.0 = corner;
            diagonale_secondaria.1 = complementi[diagonale_secondaria.0];
        }
    }
    dbg!(&diagonale_principale, &diagonale_secondaria);
    dbg!(&positions[2]);
    dbg!(&positions[1]);
    dbg!(&positions[3]);

    // Get the coordinates of the corners
    let corner_1 = 0;

    return 0;
    // return res as i32;
}

/// Parses the input to return the data structure to resolve the problem
fn parse_input(input: Vec<u8>) -> Connections{
    let lines = lines_from_bytes(input);
    let mut conn = Connections{connections: Vec::new(), active: Vec::new()};
    for _i in 0..3000{conn.connections.push(Vec::new());conn.active.push(true)}

    for line in lines{
        let copied_line = line.clone();
        let ignore_eof: Vec<&[u8]> = copied_line.split(|x| *x == b'\n').collect();
        let parts: Vec<&[u8]>  = ignore_eof[0].split(|x| *x == b'-').collect();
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
        let mut res = 0;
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
                    // data.active[i] = false;
                }
            }
            for i in to_remove{
                data.active[i] = false;
            }
            let mut active = 0;
            for j in &data.active{
                if *j{
                    active += 1;
                }
            }
            if active == 1{break}
        }

        for (i,j) in data.active.iter().enumerate(){
            if *j{res = i}
        }
        assert_eq!(res, 6);
    }

    #[test]
    fn day6_part2() {
        let input = load_generic_input_file("test_6");
        let mut data = parse_input(input);
        let mut res = 0;
        assert_eq!(res, 0);
    }

    /// Check whether the parser is correct
    #[test]
    fn check_the_parser() {
        let input = load_generic_input_file("test_6");
        let data = parse_input(input);
        assert_eq!(vec![8, 5], data.connections[7]);
        assert_eq!(vec![9,8,1,5], data.connections[6]);

        let input = load_generic_input_file(DAY_PART1);
        let data = parse_input(input);
        assert_eq!(4, data.connections[1234].len());
    }

}