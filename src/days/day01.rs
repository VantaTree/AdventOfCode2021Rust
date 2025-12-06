use super::{read_lines};

const FILENAME:&str = "inputs/main/1.txt";

pub fn run() -> (){

    let mut times_increased = -1;
    let mut prev_depth = 0;
    
    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines {
            if let Ok(ip) = line {

                let depth = ip.parse::<i32>().unwrap();
                if depth > prev_depth{
                    times_increased += 1;
                }
                prev_depth = depth

            }
        }
    }
    
    println!("{}", times_increased)
}

pub fn run2() -> (){

    let mut times_increased = -3;
    let mut prev_depths = [0, 0, 0, 0];
    
    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines {
            if let Ok(ip) = line {

                let curr_depth = ip.parse::<i32>().unwrap();
                
                prev_depths[0] = prev_depths[1];
                prev_depths[1] = prev_depths[2];
                prev_depths[2] = prev_depths[3];
                prev_depths[3] = curr_depth;

                let prev_depth_avg = prev_depths[0]+prev_depths[1]+prev_depths[2];
                let curr_depth_avg = prev_depths[3]+prev_depths[1]+prev_depths[2];

                if curr_depth_avg > prev_depth_avg{
                    times_increased += 1;
                }

            }
        }
    }

    println!("{}", times_increased)
}