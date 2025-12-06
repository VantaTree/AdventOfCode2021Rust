use super::{read_lines};
use std::cmp::{max, min};

const FILENAME:&str = "inputs/main/5.txt";

pub fn run(){

    let mut points_vec:Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut max_x = 0;
    let mut max_y = 0;

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let mut points = ip.split(" -> ").into_iter();
                let mut p1 = points.next().unwrap().split(",").into_iter().map(|n| n.parse::<i32>().unwrap());
                let mut p2 = points.next().unwrap().split(",").into_iter().map(|n| n.parse::<i32>().unwrap());

                let x1 = p1.next().unwrap() as usize;
                let y1 = p1.next().unwrap() as usize;
                let x2 = p2.next().unwrap() as usize;
                let y2 = p2.next().unwrap() as usize;

                if x1 == x2 || y1 == y2{
                    points_vec.push((x1, y1, x2, y2))
                }

                max_x = max(max_x, max(x1, x2));
                max_y = max(max_y, max(y1, y2));

            }
        }
    }

    let mut grid:Vec<Vec<i32>> = vec![vec![0; max_x+1]; max_y+1];

    for (x1, y1, x2, y2) in points_vec.iter(){
        
        if x1 == x2{

            let y_range = if y2 < y1{
                *y2..=*y1
            }else {*y1..=*y2};

            for y in y_range{
                grid[y][*x1] += 1;
            }
        }

        if y1 == y2{

            let x_range = if x2 < x1{
                *x2..=*x1
            }else {*x1..=*x2};

            for x in x_range{
                grid[*y1][x] += 1;
            }
        }
    }

    let mut high_over_lap_count = 0;

    // println!("{:?}\n", points_vec);

    for row in grid.iter(){
        for num in row.iter(){
            if *num >= 2{
                high_over_lap_count += 1;
            }
        }
        // println!("{:?}", row);
    }

    println!("{high_over_lap_count}")

}

pub fn run2(){

    let mut points_vec:Vec<(usize, usize, usize, usize)> = Vec::new();
    let mut max_x = 0;
    let mut max_y = 0;

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let mut points = ip.split(" -> ").into_iter();
                let mut p1 = points.next().unwrap().split(",").into_iter().map(|n| n.parse::<i32>().unwrap());
                let mut p2 = points.next().unwrap().split(",").into_iter().map(|n| n.parse::<i32>().unwrap());

                let x1 = p1.next().unwrap() as usize;
                let y1 = p1.next().unwrap() as usize;
                let x2 = p2.next().unwrap() as usize;
                let y2 = p2.next().unwrap() as usize;

                points_vec.push((x1, y1, x2, y2));

                max_x = max(max_x, max(x1, x2));
                max_y = max(max_y, max(y1, y2));

            }
        }
    }

    let mut grid:Vec<Vec<i32>> = vec![vec![0; max_x+1]; max_y+1];

    for (x1, y1, x2, y2) in points_vec.iter(){
        
        if x1 == x2{

            let y_range = if y2 < y1{
                *y2..=*y1
            }else {*y1..=*y2};

            for y in y_range{
                grid[y][*x1] += 1;
            }
        }
        else if y1 == y2{

            let x_range = if x2 < x1{
                *x2..=*x1
            }else {*x1..=*x2};

            for x in x_range{
                grid[*y1][x] += 1;
            }
        }
        else{

            let point = if y2 > y1 {(x1, y1)} else {(x2, y2)};
            let point2 = if y2 <= y1 {(x1, y1)} else {(x2, y2)};

            for j in 0..x1.abs_diff(*x2)+1{
                let x = if point2.0 > point.0 {point.0+j} else{point.0-j};
                grid[point.1+j][x] += 1;
            }

        }
    }

    let mut high_over_lap_count = 0;

    // println!("{:?}\n", points_vec);

    for row in grid.iter(){
        for num in row.iter(){
            if *num >= 2{
                high_over_lap_count += 1;
            }
        }
        // println!("{:?}", row.iter().map( |&id| id.to_string() + "").collect::<String>());
    }

    println!("{high_over_lap_count}")

}

