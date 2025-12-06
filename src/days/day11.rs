use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/example/11.txt";
// const STEPS:u32 = 100; // part 1
const STEPS:u32 = u32::MAX; // part 2

pub fn run() -> (){

    let mut octo_grid:[Vec<u32>; 10] = Default::default();

    if let Ok(lines) = read_lines(FILENAME) {
        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {

                let row = ip.chars().map(|n| n.to_digit(10).unwrap()).collect::<Vec<u32>>();
                octo_grid[i] = row;
            }
        }
    }

    let mut total_flashes: u32 = 0;
    let mut setp_with_all_flash: u32 = 0;

    for step in 0..STEPS{

        let mut flashed: HashSet<(usize, usize)> = HashSet::new();
        let mut flashes_in_this_step = 0;

        for y in 0..10{
            for x in 0..10{

                if flashed.contains(&(x, y)){ continue }

                octo_grid[y][x] += 1;
                if octo_grid[y][x] == 10{
                    flash_octo(&mut flashed, &mut octo_grid, &mut flashes_in_this_step, x, y);
                }
                
            }
        }

        total_flashes += flashes_in_this_step;
        if flashes_in_this_step == 100 && STEPS == u32::MAX{
            setp_with_all_flash = step+1;
            break
        }

    }

    for row in octo_grid.iter(){
        println!("{:?}", row.into_iter().map(|n| n.to_string()).collect::<String>());
    }

    println!("Total Flashes: {:?}", total_flashes);
    println!("Step when everyone Flashes: {:?}", setp_with_all_flash);


}


fn flash_octo(flashed:&mut HashSet<(usize, usize)>, octo_grid:&mut [Vec<u32>; 10], total_flashes:&mut u32, x:usize, y:usize){

    octo_grid[y][x] = 0;
    flashed.insert((x, y));
    *total_flashes += 1;

    for dy in -1..=1{
        for dx in -1..=1{

            let ax = x as i32 + dx;
            let ay = y as i32 + dy;

            if ax < 0 || ax >= 10 || ay < 0 || ay >= 10{ continue }

            if flashed.contains(&(ax as usize, ay as usize)){ continue }

            octo_grid[ay as usize][ax as usize] += 1;

            if octo_grid[ay as usize][ax as usize] == 10{
                flash_octo(flashed, octo_grid, total_flashes, ax as usize, ay as usize)
            }

        }
    }

}
