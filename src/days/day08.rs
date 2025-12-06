use super::{read_lines, read_file};
use core::num;
use std::{collections::{HashMap, HashSet}};

const FILENAME:&str = "inputs/main/8.txt";

pub fn run() -> (){

    let mut data:Vec<[Vec<String>; 2]> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let mut splited = ip.split(" | ").into_iter();
                let  input = splited.next().unwrap().split(" ").into_iter().map(|s| s.to_string()).collect::<Vec<String>>();
                let output = splited.next().unwrap().split(" ").into_iter().map(|s| s.to_string()).collect::<Vec<String>>();

                data.push([input, output]);
            }
        }
    }

    let mut unique_number_segment_count:usize = 0;

    for i in 0..data.len(){
        let count = data[i][1].clone()
        .into_iter()
        .filter(|s| s.len()==2 || s.len()==3 || s.len()==4 || s.len()==7).count();
        unique_number_segment_count += count;
    }

    println!("{unique_number_segment_count}")

}

pub fn run2() -> (){

    let mut data:Vec<[Vec<HashSet<char>>; 2]> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let mut splited = ip.split(" | ").into_iter();
                let mut input = splited.next().unwrap().split(" ").into_iter().map(|s| s.chars().into_iter().collect::<HashSet<char>>()).collect::<Vec<HashSet<char>>>();
                let output = splited.next().unwrap().split(" ").into_iter().map(|s| s.chars().into_iter().collect::<HashSet<char>>()).collect::<Vec<HashSet<char>>>();
                input.sort_by_key(|v| v.len());  // 2, 3, 4, 5, 5, 5, 6, 6, 6, 7

                data.push([input, output]);
            }
        }
    }

    let mut answer: u64 = 0;
    
    for i in 0..data.len(){

        let mut num_map: [usize; 10] = [0; 10];
        
        let mut input = &mut data[i][0];
        
        num_map[8] = 9;
        num_map[1] = 0;
        num_map[7] = 1;
        num_map[4] = 2;

        for i in 3..=5{

            let seven_inter = input[i].intersection(&input[num_map[7]]).into_iter().count();

            if seven_inter == 3 && num_map[3] == 0{
                num_map[3] = i;
                continue
            }

            let four_inter = input[i].intersection(&input[num_map[4]]).into_iter().count();
            if four_inter == 2{
                num_map[2] = i;
            }else if four_inter == 3{
                num_map[5] = i;
            }

        }

        for i in 6..=8{

            let seven_inter =  input[i].intersection(&input[num_map[7]]).into_iter().count();
            if seven_inter == 2 && num_map[6] == 0{
                num_map[6] = i;
                continue
            }

            let four_inter = input[i].intersection(&input[num_map[4]]).into_iter().count();
            if four_inter == 4{
                num_map[9] = i;
            }else if four_inter == 3{
                num_map[0] = i;
            }
        }

        // println!("{:?}", num_map);

        let mut output_number = 0;
        
        for (j, output) in data[i][1].iter().rev().enumerate(){

            let mut number:usize = 0;

            match output.len(){
                2 => {number = 1;},
                3 => {number = 7;},
                4 => {number = 4;},
                7 => {number = 8;},
                _ => {
                    let n_i = data[i][0].iter().position(|n| n==output).unwrap();
                    number = num_map.iter().position(|&n| n==n_i).unwrap();
                }
            }
            output_number += number * (10 as usize).pow(j as u32);
            
        }

        answer += output_number as u64;

    }

    println!("{answer}");


}
