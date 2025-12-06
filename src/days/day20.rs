use super::{read_lines, read_file};
use core::time;
use std::{collections::{HashMap, HashSet}, hash::Hash};

const FILENAME:&str = "inputs/main/20.txt";
// const TIMES:usize = 2; // part 1
const TIMES:usize = 50; // part 2
// const SIZE:i32 = 5; // example
const SIZE:i32 = 100; // main

pub fn run() -> (){

    let mut algorithm:Vec<usize> = Vec::new();
    let mut is_alg = true;
    let mut image:HashSet<(i32, i32)>= HashSet::new();


    if let Ok(lines) = read_lines(FILENAME){

        for (j, text) in lines.enumerate(){
            if let Ok(ip) = text{
                if ip.is_empty(){
                    is_alg = false;
                    continue;
                }

                if is_alg{
                    algorithm = ip.chars().map(|c| if c == '#'{1} else{0} ).collect::<Vec<usize>>();
                    continue;
                }

                for (i, c) in ip.chars().enumerate(){
                    if c == '#'{
                        image.insert((i as i32, (j-2) as i32));
                    }
                }
            }
        }
    }

    for times in 0..TIMES as i32{

        let mut image_new:HashSet<(i32, i32)> = HashSet::new();
        let bg:usize = if algorithm[0] == 1 && algorithm[algorithm.len()-1] == 0 && times % 2 != 0 {1} else {0};
        
        for j in -times-1..=SIZE+times{
            for i in -times-1..=SIZE+times{

                let mut bits:usize = 0;

                for k in (0..9){
                        let y:i32 = k/3 - 1 + j;
                        let x:i32 = k%3 - 1 + i;

                    if ( x <= -times-1 || x >= SIZE+times || y <= -times-1 || y >= SIZE+times ) && bg == 1{
                        bits += 2_usize.pow(8 - k as u32);
                    } else if image.contains(&(x, y)){
                        bits += 2_usize.pow(8 - k as u32);
                    }
                }

                if algorithm[bits] == 1{ 
                    image_new.insert((i as i32, j as i32));
                    // if i == -times[0]-1 {expands[0] = true};
                    // if i == SIZE+times[2] {expands[2] = true};
                    // if j == -times[1]-1 {expands[1] = true};
                    // if j == SIZE+times[3] {expands[3] = true};
                }
            }
        }

        image = image_new;
        // for ii in 0..4{
        //     if expands[ii]{
        //         expands[ii] = false;
        //         times[ii] += 1;
        //     }
        // }
    }

    // println!("{:?}", image);

    // let mut grid:[[char; SIZE as usize +(TIMES*2)]; SIZE as usize +(TIMES*2)] 
    //         = [['.'; SIZE as usize +(TIMES*2)]; SIZE as usize +(TIMES*2)];
    // for (x, y) in image.iter(){
    //     grid[(y + (TIMES as i32)) as usize][(x + (TIMES as i32)) as usize] = '#';
    // }

    // for ll in grid.into_iter(){
    //     println!("{:?}", String::from_iter(ll));
    // }

    // let pixels:usize = ((SIZE as usize+TIMES*2)*(SIZE as usize+TIMES*2)) as usize - image.len();
    let pixels:usize = image.len();
    println!("{pixels}");

    


}
