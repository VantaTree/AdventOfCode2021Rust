use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/main/13.txt";

enum Fold{
    X(u32),
    Y(u32)
}

pub fn run() -> (){

    let mut points: HashSet<(u32, u32)> = HashSet::new();
    let mut instructions:Vec<Fold> = Vec::new();
    let mut reading_points = true;

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                if ip == ""{
                    reading_points = false;
                    continue
                }

                if reading_points{
                    let mut splited_line = ip.split(",");
                    let x = splited_line.next().unwrap().parse::<u32>().unwrap();
                    let y = splited_line.next().unwrap().parse::<u32>().unwrap();
                    points.insert((x, y));
                } else {
                    let mut splited_line = ip.split("=");
                    let side = splited_line.next().unwrap();
                    let coord = splited_line.next().unwrap().parse::<u32>().unwrap();
                    if side.ends_with("x"){
                        instructions.push(Fold::X(coord))
                    } else if side.ends_with("y"){
                        instructions.push(Fold::Y(coord))
                    }
                }

            }
        }
    }


    for (i, fold) in instructions.into_iter().enumerate(){
        match fold{
            Fold::X(x) => {
                for p in points.clone().into_iter(){
                    if p.0 > x{
                        points.remove(&p);
                        points.insert((x - (p.0 - x), p.1));
                    }
                }
            },
            Fold::Y(y) => {
                for p in points.clone().into_iter(){
                    if p.1 > y{
                        points.remove(&p);
                        points.insert((p.0, y - (p.1 - y)));
                    }
                }
            },
        }
        if i == 0{
            println!("Part 1: {}", points.len());
        }
    }

    let mut max_x:u32 = 0;
    let mut max_y:u32 = 0;

    for p in points.iter(){
        if p.0 > max_x{
            max_x = p.0
        }
        if p.1 > max_y{
            max_y = p.1
        }
    }

    let mut display:Vec<Vec<char>> = vec![vec!['.'; (max_x+1) as usize]; (max_y+1) as usize];
    for (x, y) in points.iter(){
        display[*y as usize][*x as usize] = '#';
    }
    for row in display.iter(){
        println!("{}", row.into_iter().collect::<String>());
    } // GJZGLUPJ

}