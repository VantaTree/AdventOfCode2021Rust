use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet, BinaryHeap};
use std::cmp::Ordering;

const FILENAME:&str = "inputs/main/15.txt";

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node{
    pos:(usize, usize),
    risk:u32
}
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.risk.cmp(&self.risk)
            .then_with(|| self.pos.cmp(&other.pos))
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn run() -> (){

    let mut map:Vec<Vec<u32>> = Vec::new();
    let mut dist_map:Vec<Vec<u32>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {

                let row = ip.chars().map(|n| n.to_digit(10).unwrap()).collect::<Vec<u32>>();
                dist_map.push( (0..row.len()).map(|_| u32::MAX).collect() );
                map.push(row);


            }
        }
    }

    let start_pos = (0usize, 0usize);
    let end_pos = (map[0].len()-1, map.len()-1);
    let mut min_risk_dist = u32::MAX;
    let mut queue:BinaryHeap<Node> = BinaryHeap::new();

    dist_map[start_pos.1][start_pos.0] = 0;
    queue.push(Node {pos: start_pos, risk: 0});

    while let Some( Node {pos, risk}) = queue.pop(){

        if pos == end_pos{
            min_risk_dist = risk;
            break;
        }

        let (x, y) = pos;

        if risk > dist_map[y][x]{ continue }
        
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)]{
            let ax = x as i32 + dx;
            let ay = y as i32 + dy;

            if ax < 0 || ay < 0 || ax >= map[0].len() as i32 || ay >= map.len() as i32{ continue }

            let new_node = Node {pos: (ax as usize, ay as usize), risk: risk+map[ay as usize][ax as usize]};
            if new_node.risk < dist_map[ay as usize][ax as usize]{
                queue.push(new_node);
                dist_map[ay as usize][ax as usize] = new_node.risk;
            }
        }
    }

    
    println!("{min_risk_dist}");


}

pub fn run2() -> (){

    let mut map:Vec<Vec<u32>> = Vec::new();
    let mut dist_map:Vec<Vec<u32>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {

                let row = ip.chars().map(|n| n.to_digit(10).unwrap()).collect::<Vec<u32>>();
                map.push(row);


            }
        }
    }

    for i in 0..map.len()*5{
        dist_map.push( (0..map[0].len()*5).map(|_| u32::MAX).collect() );
    }

    let start_pos = (0usize, 0usize);
    let end_pos = (map[0].len()*5-1, map.len()*5-1);
    let mut min_risk_dist = u32::MAX;
    let mut queue:BinaryHeap<Node> = BinaryHeap::new();

    dist_map[start_pos.1][start_pos.0] = 0;
    queue.push(Node {pos: start_pos, risk: 0});

    while let Some( Node {pos, risk}) = queue.pop(){

        if pos == end_pos{
            min_risk_dist = risk;
            break;
        }

        let (x, y) = pos;

        if risk > dist_map[y][x]{ continue }
        
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)]{
            let ax = x as i32 + dx;
            let ay = y as i32 + dy;

            if ax < 0 || ay < 0 || ax >= map[0].len() as i32 *5 || ay >= map.len() as i32 *5{ continue }

            let times = (ay as usize /map.len() + ax as usize /map[0].len()) as u32;
            let mut new_risk = map[ay as usize %map.len()][ax as usize %map[0].len()] + times;
            new_risk = (((new_risk as i32 -1) %9) +1) as u32;
            let new_node = Node {pos: (ax as usize, ay as usize), risk: risk+new_risk};
            if new_node.risk < dist_map[ay as usize][ax as usize]{
                queue.push(new_node);
                dist_map[ay as usize][ax as usize] = new_node.risk;
            }
        }
    }

    
    println!("{min_risk_dist}");


}