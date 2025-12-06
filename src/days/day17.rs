use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/main/17.txt";

pub fn run() -> (){

    let data = read_file(FILENAME);
    let data = data.trim_start_matches("target area: ");
    let mut splitted = data.split(", ");
    let mut x_split = splitted.next().unwrap().split("=").last().unwrap().split("..");
    let mut y_split = splitted.next().unwrap().split("=").last().unwrap().split("..");

    let x_range = (x_split.next().unwrap().parse::<i32>().unwrap(), x_split.next().unwrap().parse::<i32>().unwrap());
    let y_range = (y_split.next().unwrap().parse::<i32>().unwrap(), y_split.next().unwrap().parse::<i32>().unwrap());

    let max_y_vel = y_range.0.abs() - 1;

    println!("{:?}", (max_y_vel*max_y_vel + max_y_vel) / 2);

}

pub fn run2() -> (){

    let data = read_file(FILENAME);
    let data = data.trim_start_matches("target area: ");
    let mut splitted = data.split(", ");
    let mut x_split = splitted.next().unwrap().split("=").last().unwrap().split("..");
    let mut y_split = splitted.next().unwrap().split("=").last().unwrap().split("..");

    let x_range = (x_split.next().unwrap().parse::<i32>().unwrap(), x_split.next().unwrap().parse::<i32>().unwrap());
    let y_range = (y_split.next().unwrap().parse::<i32>().unwrap(), y_split.next().unwrap().parse::<i32>().unwrap());

    let mut valid_x: Vec<(i32, u32)> = Vec::new();
    for x in 0..=x_range.1{
        if x >= x_range.0 && x <= x_range.1{
            valid_x.push((x, 1));
        }else {
            let mut new_x = 0;
            for i in (0..=x).rev(){
                new_x += i;
                if new_x >= x_range.0 && new_x <= x_range.1{
                    valid_x.push((x, (x-i+1) as u32));
                    break;
                }
            }
        }
    }

    let mut total_initial_vel = 0;
    for (x, steps) in valid_x.iter(){
        for y in (y_range.0..=y_range.0.abs()){
            let mut y_vel = y;
            let mut y_pos = 0;
            let mut x_vel = *x;
            let mut x_pos = 0;
            for step in 0..250{
                y_pos += y_vel;
                x_pos += x_vel;
                y_vel -= 1;
                if x_vel > 0 { x_vel -= 1; }
                if y_pos >= y_range.0 && y_pos <= y_range.1 && x_pos >= x_range.0 && x_pos <= x_range.1{
                    total_initial_vel += 1;
                    // println!("{x}, {y}");
                    break
                }
            }
        }
    }

    println!("ANS: {:?}", total_initial_vel);
    // println!("{:?}", valid_x);

}



