use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/main/18.txt";

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Structure{
    OPEN,
    CLOSE,
    LEFT(u32),
    RIGHT(u32),
} use Structure::*;


pub fn run() -> (){

    let mut numbers:Vec<Vec<Structure>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {
                let mut number:Vec<Structure> = Vec::new();

                let mut first_pair = true;
                for chr in ip.chars(){
                    match chr{
                        '[' => {
                            number.push(OPEN);
                            first_pair = true;
                        },
                        ']' => {
                            number.push(CLOSE);
                        },
                        ',' => {
                            first_pair = false;
                        },
                        _ => {
                            let n:u32 = chr.to_digit(10).unwrap();
                            let value = if first_pair {LEFT(n)} else { RIGHT(n) };
                            number.push(value);
                        }
                    }
                }
                numbers.push(number);

            }
        }
    }

    for j in 1..numbers.len(){

        add_numbers(&mut numbers, 0, j);
        // println!("added");
        // println!("{:?}", convert_num_to_str(&numbers[0]));
        // println!("");

        loop{

            while explode_first_pair(&mut numbers[0]) {
                // println!("explodes");
                // println!("{:?}", convert_num_to_str(&numbers[0]));
                // println!("");
            }

            if ! split_first_value(&mut numbers[0]){
                break
            }else {
                // println!("splited");
                // println!("{:?}", convert_num_to_str(&numbers[0]));
                // println!("");
            }
        }

    }

    println!("{}", convert_num_to_str(&numbers[0]));
    println!("{}", calculate_magnitude(&mut numbers[0]));
    

}


pub fn run2() -> (){

    let mut numbers:Vec<Vec<Structure>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {
                let mut number:Vec<Structure> = Vec::new();

                let mut first_pair = true;
                for chr in ip.chars(){
                    match chr{
                        '[' => {
                            number.push(OPEN);
                            first_pair = true;
                        },
                        ']' => {
                            number.push(CLOSE);
                        },
                        ',' => {
                            first_pair = false;
                        },
                        _ => {
                            let n:u32 = chr.to_digit(10).unwrap();
                            let value = if first_pair {LEFT(n)} else { RIGHT(n) };
                            number.push(value);
                        }
                    }
                }
                numbers.push(number);

            }
        }
    }

    let mut max_magnitude:u32 = 0;

    for i in 0..numbers.len(){
        for j in 0..numbers.len(){

            if i == j{ continue }

            let mut added_nums = numbers.clone();

            add_numbers(&mut added_nums, i, j);

            loop{

                while explode_first_pair(&mut added_nums[i]) {
                }

                if ! split_first_value(&mut added_nums[i]){
                    break
                }
            }

            let new_mag = calculate_magnitude(&mut added_nums[i]);
            if new_mag > max_magnitude{
                max_magnitude = new_mag;
            }

        }
    }

    println!("{}", max_magnitude);
    

}


fn add_numbers(numbers:&mut Vec<Vec<Structure>>, i:usize, j:usize){
    let mut second_num = numbers[j].clone();
    numbers[i].append(&mut second_num);
    numbers[i].insert(0, OPEN);
    numbers[i].push(CLOSE);
}


fn explode_first_pair(num:&mut Vec<Structure>) -> bool{

    let mut nests:u32 = 0;
    let mut pair_to_be_ex: Option<usize> = None;
    let num_len = num.len();

    for (i, structure) in num.iter().enumerate(){
        match structure{
            OPEN => {
                nests += 1;
                pair_to_be_ex = None;
            },
            CLOSE => {
                nests -= 1;
                pair_to_be_ex = None;
            },
            LEFT(_) => {
                if nests >= 5{
                    pair_to_be_ex = Some(i);
                }
            },
            RIGHT(_) => {
                if pair_to_be_ex != None{
                    break;
                }
            },
        }
    }

    if let Some(i) = pair_to_be_ex{
        if let LEFT(left) = num[i] {
            if let RIGHT(right) = num[i+1]{
                
                for struc in num.iter_mut().rev().skip(num_len-i){
                    if let LEFT(old) = struc{
                        *struc = LEFT(*old+left);
                        break
                    }else if let RIGHT(old) = struc{
                        *struc = RIGHT(*old+left);
                        break
                    }
                }
                for struc in num.iter_mut().skip(i+2){
                    if let RIGHT(old) = struc{
                        *struc = RIGHT(*old+right);
                        break
                    } else if let LEFT(old) = struc{
                        *struc = LEFT(*old+right);
                        break
                    }
                }
            }else {panic!("num[{i}+1], is not RIGHT O.o?")}
        }else {panic!("num[{i}], is not LEFT O.o?")}

        num.remove(i+2);
        num.remove(i+1);
        num.remove(i);
        num.remove(i-1);

        let element = match num[i-2]{
            OPEN => {LEFT(0)},
            LEFT(_) => {RIGHT(0)},
            CLOSE => {panic!("A CLOSE HOW 0.o?")},
            RIGHT(_) => {panic!("A RIGHT Value HOW 0.o?")}
        };
        num.insert(i-1, element);
        return true;
    }
    return false
}


fn split_first_value(num:&mut Vec<Structure>) -> bool{

    let mut val_to_slit: Option<(usize, u32)> = None;
    for (i, struc) in num.iter().enumerate(){
        match struc{
            LEFT(v)|RIGHT(v) => {
                if *v >= 10{
                    val_to_slit = Some((i, *v));
                    break;
                }
            },
            OPEN|CLOSE => {}
        }
    }

    if let Some((i, value)) = val_to_slit{
        num.remove(i);
        num.insert(i, OPEN);
        num.insert(i+1, LEFT( value/2 ));
        num.insert(i+2, RIGHT( (value+1)/2 ));
        num.insert(i+3, CLOSE);
        return true;
    }
    return false
}


fn convert_num_to_str(num:&Vec<Structure>) -> String{

    let mut output:Vec<String> = Vec::new();

    for struc in num.iter(){
        match struc{
            OPEN => {
                if ! output.is_empty() && (&output[output.len()-1] == "]" || &output[output.len()-1] != "[") {
                    output.push(",".to_string());
                }
                output.push("[".to_string());
            },
            CLOSE => {
                output.push("]".to_string());
            },
            LEFT(v) => {
                output.push(v.to_string());
            },
            RIGHT(v) => {
                output.push(",".to_string());
                output.push(v.to_string());
            },
        }
    }
    output.into_iter().collect::<String>()
}


fn calculate_magnitude(num:&mut Vec<Structure>) -> u32{
    
    while !num.is_empty(){
        let mut value_to_left: Option<usize> = None;

        for (i, struc) in num.iter().enumerate(){
            match struc{
                OPEN|CLOSE => {
                    value_to_left = None;
                },
                LEFT(_)|RIGHT(_) => {
                    if value_to_left != None{
                        break
                    }
                    value_to_left = Some(i);
                },

            }
        }

        if let Some(i) = value_to_left{

            let mut mag = 0u32;

            if let LEFT(left) = num[i]{
                if let RIGHT(right) = num[i+1]{
                    mag = left*3 + right*2;
                } else { panic!("Shit Value not RIGHT: {i}+1") }
            } else { panic!("Shit Value not LEFT: {i}") }

            num.remove(i+2);
            num.remove(i+1);
            num.remove(i);
            num.remove(i-1);

            if i-1 == 0{
                return mag
            }

            let element = match num[i-2]{
                OPEN => {LEFT(mag)},
                LEFT(_) => {RIGHT(mag)},
                CLOSE => {panic!("A CLOSE HOW 0.o?")},
                RIGHT(_) => {panic!("A RIGHT Value HOW 0.o?")}
            };
            num.insert(i-1, element);
        }

    }

    panic!("Noo mag calculation GONE WRONG")

}

