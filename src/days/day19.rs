use super::{read_lines, read_file};
use std::{collections::{HashMap, HashSet}, ops::Add};

const FILENAME:&str = "inputs/example/19.txt";

#[derive(Debug, Clone)]
struct Beacon{
    pos:(i32, i32, i32),
    rel_pos_map:HashMap<(i32, i32, i32), usize>
} impl Beacon{

    pub fn new(pos:(i32, i32, i32)) -> Self{
        Self{pos, rel_pos_map:HashMap::new()}
    }

    pub fn add_relative(&mut self, beacon_list:&Vec<Beacon>, i:usize){
        self.rel_pos_map.clear();
        for (j, beacon) in beacon_list.iter().enumerate(){
            if i == j{ continue }
            let rel_pos = sub_pos(beacon.pos, self.pos);
            *self.rel_pos_map.entry(rel_pos).or_insert(0) += 1;
        }
    }
}

#[derive(Debug, Clone)]
struct Scanner{
    pos:(i32, i32, i32),
    orient:usize,
    beacons:Vec<Beacon>
} impl Scanner{
    
    pub fn new() -> Self{
        Self{pos:(0, 0, 0), orient:0, beacons:Vec::new()}
    }
}

fn add_pos<T: std::ops::Add<Output = T> + Copy>(p1:(T, T, T), p2:(T, T, T)) -> (T, T, T){
    (p1.0 + p2.0, p1.1 + p2.1, p1.2 + p2.2)
}

fn sub_pos<T: std::ops::Sub<Output = T> + Copy>(p1:(T, T, T), p2:(T, T, T)) -> (T, T, T){
    (p1.0 - p2.0, p1.1 - p2.1, p1.2 - p2.2)
}

fn find_common(scanners:&mut Vec<Scanner>, i:usize, j:usize) -> Option<((i32, i32, i32), usize)>{

    let mut valid_orien:Option<usize> = None;
    let mut scanner_j_pos:Option<(i32, i32, i32)> = None;
    let sc1_pos = scanners[i].pos;

    for b1 in scanners[i].beacons.iter(){
        for b2 in scanners[j].beacons.iter(){
            for orien in 0..24{
                let mut rel_common = 0;
                for (b1_rel_pos, count) in b1.rel_pos_map.iter(){
                    if let Some(count) = b2.rel_pos_map.get(&orient(*b1_rel_pos, orien)){
                        rel_common += count;
                    }
                    if rel_common >= 11{
                        let new_pos = un_orient(b2.pos, orien);
                        return Some((sub_pos(add_pos(b1.pos, sc1_pos), new_pos), orien))
                    }
                }

            }
        }
    }
    None
}

fn process_scanner(scanners:&mut Vec<Scanner>, i:usize, j:usize){

    if let Some((pos, orien)) = find_common(scanners, i, j){

        scanners[j].pos = pos;
        let beacon_list = &scanners[j].beacons.clone();
        for (index, b2) in scanners[j].beacons.iter_mut().enumerate(){
            b2.pos = un_orient(b2.pos, orien);
            // let old_rel_map = b2.rel_pos_map.clone();
            // b2.rel_pos_map.clear();
            // b2.add_relative(beacon_list, index)
        }
        println!("Found overlap in Scanner {i} and {j} at {:?}", pos);
    }
}


pub fn run() -> (){

    let mut scanners:Vec<Scanner> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        let mut scanner:Scanner = Scanner::new();
        for line in lines {
            if let Ok(ip) = line {

                if &ip == ""{
                    scanners.push(scanner);
                    scanner = Scanner::new();
                } else if ! ip.starts_with("---"){
                    let mut pos_iter = ip.split(",").map(|n| n.parse::<i32>().unwrap());
                    let pos = (pos_iter.next().unwrap(), pos_iter.next().unwrap(), pos_iter.next().unwrap());
                    scanner.beacons.push(Beacon::new(pos));
                }
            }
        }
        scanners.push(scanner);
    }

    for scanner in scanners.iter_mut(){
        let beaonn_list = &scanner.beacons.clone();
        for (i, beacon) in scanner.beacons.iter_mut().enumerate(){
            beacon.add_relative(beaonn_list, i);
        }
    }

    let mut corrected:Vec<usize> = vec![0];
    let mut remaining:Vec<usize> = Vec::from_iter(1..scanners.len());
    
    process_scanner(&mut scanners, 0, 1);
    process_scanner(&mut scanners, 1, 3);
    process_scanner(&mut scanners, 1, 4);
    process_scanner(&mut scanners, 4, 2);

}

fn orient(pos:(i32, i32, i32), orien:usize) -> (i32, i32, i32){

    let (x, y, z) = pos;
    let orients = [
    ( x,  y,  z),
    ( y,  z,  x),
    ( z,  x,  y),

    (-x,  z,  y),
    (-y,  x,  z),
    (-z,  y,  x),
    
    ( x, -z,  y),
    ( y, -x,  z),
    ( z, -y,  x),

    ( x,  z, -y),
    ( y,  x, -z),
    ( z,  y, -x),

    (-x, -y,  z),
    (-y, -z,  x),
    (-z, -x,  y),

    ( x, -y, -z),
    ( y, -z, -x),
    ( z, -x, -y),

    (-x,  y, -z),
    (-y,  z, -x),
    (-z,  x, -y),

    (-x, -z, -y),
    (-y, -x, -z),
    (-z, -y, -x),
    ];
    return orients[orien]
}


fn un_orient(pos:(i32, i32, i32), orien:usize) -> (i32, i32, i32){

    let (x, y, z) = pos;
    let orients = [
    ( x,  y,  z),
    ( z,  x,  y),
    ( y,  z,  x),

    (-x,  z,  y),
    ( y, -x,  z),
    ( z,  y, -x),
    
    ( x,  z, -y),
    (-y,  x,  z),
    ( z, -y,  x),

    ( x, -z,  y),
    ( y,  x, -z),
    (-z,  y,  x),

    (-x, -y,  z),
    ( z, -x, -y),
    (-y,  z, -x),

    ( x, -y, -z),
    (-z,  x, -y),
    (-y, -z,  x),

    (-x,  y, -z),
    (-z, -x,  y),
    ( y, -z, -x),

    (-x, -z, -y),
    (-y, -x, -z),
    (-z, -y, -x),
    ];

    return orients[orien]
}


