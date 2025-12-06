use super::{read_lines};

const FILENAME:&str = "inputs/main/2.txt";

pub fn run() -> (){

    let mut pos = 0;
    let mut depth = 0;

    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines {
            if let Ok(ip) = line {

                let splited:Vec<&str> = ip.split(" ").collect();
                let num:i32 = splited[1].parse::<i32>().unwrap();

                if splited[0] == "forward"{
                    pos += num;
                }else if splited[0] == "down"{
                    depth += num;
                }
                else if splited[0] == "up"{
                    depth -= num;
                }else {
                    println!("WTF {ip}")
                }
            }
        }
    }

    println!("{}", depth*pos)
    
}

pub fn run2() -> (){

    let mut pos = 0;
    let mut aim = 0;
    let mut depth = 0;

    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines {
            if let Ok(ip) = line {

                let splited:Vec<&str> = ip.split(" ").collect();
                let num:i32 = splited[1].parse::<i32>().unwrap();

                if splited[0] == "forward"{
                    pos += num;
                    depth += aim*num;
                }else if splited[0] == "down"{
                    aim += num;
                }
                else if splited[0] == "up"{
                    aim -= num;
                }else {
                    println!("WTF {ip}")
                }
            }
        }
    }

    println!("{}", depth*pos)
    
}
