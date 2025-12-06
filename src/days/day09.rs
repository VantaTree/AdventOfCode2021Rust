use super::{read_lines, read_file};
use std::{collections::{HashMap, HashSet}, hash::Hash};

const FILENAME:&str = "inputs/main/9.txt";

pub fn run() -> (){

    let mut grid:Vec<Vec<u32>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let row = ip.chars().into_iter().map(|n| n.to_digit(10).unwrap()).collect::<Vec<u32>>();
                grid.push(row);

            }
        }
    }

    let mut risk_levels = 0;

    for (y, row) in grid.iter().enumerate(){
        for (x, n) in row.iter().enumerate(){

            let mut is_low_point = true;

            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)]{
                let ax = x as i32 + dx;
                let ay = y as i32 + dy;

                if ax < 0 || ax >= row.len() as i32 || ay < 0 || ay >= grid.len() as i32{
                    continue
                }

                if n >= &grid[ay as usize][ax as usize]{
                    is_low_point = false;
                    break
                }
            }

            if is_low_point{
                risk_levels += n+1;
            }

        }
    }

    println!("{risk_levels}");

}

pub fn run2() -> (){

    let mut grid:Vec<Vec<u32>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let row = ip.chars().into_iter().map(|n| n.to_digit(10).unwrap()).collect::<Vec<u32>>();
                grid.push(row);

            }
        }
    }

    // let mut low_points:Vec<(usize, usize)> = Vec::new();
    let mut basins:Vec<HashSet<(usize, usize)>> = Vec::new();
    let mut all_basin_points:HashSet<(usize, usize)> = HashSet::new();

    for (y, row) in grid.iter().enumerate(){
        for (x, n) in row.iter().enumerate(){

            if *n == 9 || all_basin_points.contains(&(x, y)){ continue }

            let mut basin = HashSet::new();
            basin.insert((x, y));
            all_basin_points.insert((x, y));
            add_basins(&grid, &mut basin, &mut all_basin_points, x as i32, y as i32);
            basins.push(basin);

        }
    }


    let mut answer = 1;
    basins.sort_by_key(|b| b.len());
    basins.reverse();
    for i in 0..3{
        println!("{}", basins[i].len());
        answer *= basins[i].len();
    }

    println!("{answer}")


}

fn add_basins(grid:&Vec<Vec<u32>>, basin:&mut HashSet<(usize, usize)>, all_basin_points:&mut HashSet<(usize, usize)>, x:i32, y:i32){

    if grid[y as usize][x as usize] == 9{ return }

    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)]{
        let ax = x + dx;
        let ay = y + dy;

        if ax < 0 || ax >= grid[0].len() as i32 || ay < 0 || ay >= grid.len() as i32{
            continue
        }

        if grid[ay as usize][ax as usize] == 9{
            continue;
        }

        if all_basin_points.contains(&(ax as usize, ay as usize)){
            continue
        }

        basin.insert((ax as usize, ay as usize));
        all_basin_points.insert((ax as usize, ay as usize));
        add_basins(grid, basin, all_basin_points, ax, ay);
    }

}
