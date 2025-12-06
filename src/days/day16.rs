use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/main/16.txt";

pub fn run() -> (){

    let data = read_file(FILENAME);
    // let data = "C200B40A82".to_string();
    let bits = data.chars().map(|c| to_binary(c)).collect::<String>().chars().collect::<Vec<char>>();

    let mut version_sum:u32 = 0;

    let (end, value) = parse_bits(&bits, 0, &mut version_sum);

    println!("PART 1: {version_sum}");
    println!("PART 2: {value}");

}

fn parse_bits(bits: &Vec<char>, start_i:usize, version_sum:&mut u32) -> (usize, u64){

    let mut start_i = start_i;

    let version_str = (start_i..start_i+3).map(|i| bits[i]).collect::<String>();
    let version = u32::from_str_radix(&version_str, 2).unwrap();
    *version_sum += version;

    let type_str = (start_i+3..start_i+6).map(|i| bits[i]).collect::<String>();
    if &type_str == "100"{ // normal packet
        return parse_groups(bits, start_i+6);

    } else { // operator packet

        let type_ = u32::from_str_radix(&type_str, 2).unwrap();

        let len_id = bits[start_i+6];
        if len_id == '0'{
            let len_str = (start_i+7..start_i+22).map(|i| bits[i]).collect::<String>();
            let len = usize::from_str_radix(&len_str, 2).unwrap();

            let mut values: Vec<u64> = Vec::new();
            let mut new_i = start_i+22;
            while new_i < start_i+22 + len {
                let result = parse_bits(bits, new_i, version_sum);
                new_i = result.0;
                values.push(result.1);
            }
            return (new_i, operate_packet(type_, values));
            
        } else if len_id == '1'{
            let amount_str = (start_i+7..start_i+18).map(|i| bits[i]).collect::<String>();
            let amount = usize::from_str_radix(&amount_str, 2).unwrap();

            let mut values: Vec<u64> = Vec::new();
            let mut new_i = start_i+18;
            for p in 0..amount{
                let result = parse_bits(bits, new_i, version_sum);
                new_i = result.0;
                values.push(result.1);
            }
            return (new_i, operate_packet(type_, values));
        }
    }
    panic!("WHAT O.o")

}

fn parse_groups(bits: &Vec<char>, start_i:usize) -> (usize, u64){

    let mut value_bit = String::new();

    let mut start_i = start_i;
    loop{
        let prefix = bits[start_i];

        let value = (start_i+1..start_i+5).map(|i| bits[i]).collect::<String>();
        value_bit.push_str(&value);

        start_i += 5;
        if prefix == '0'{
            let value = u64::from_str_radix(&value_bit, 2).unwrap();
            return (start_i, value)
        }
    }
}

fn operate_packet(type_:u32, values:Vec<u64>) ->u64{
    match type_{
        0 => { // sum
            values.into_iter().sum::<u64>()
        },            
        1 => { //  product
            let mut result:u64 = 1;
            for val in values{ result *= val }
            result
        },
        2 => { // min
            values.into_iter().min().unwrap()
        },
        3 => { // max
            values.into_iter().max().unwrap()
        },
        5 => { // greater than
            if values[0] > values[1] { 1 } else { 0 }
        },
        6 => { // less than
            if values[0] < values[1] { 1 } else { 0 }
        },
        7 => { // equal to
            if values[0] == values[1] { 1 } else { 0 }
        },
        _ => {panic!{"Wrong packet type ID: {type_}, O_o"}}
    }
}

fn to_binary(c: char) -> &'static str {
    match c {
        '0' => "0000",
        '1' => "0001",
        '2' => "0010",
        '3' => "0011",
        '4' => "0100",
        '5' => "0101",
        '6' => "0110",
        '7' => "0111",
        '8' => "1000",
        '9' => "1001",
        'A' => "1010",
        'B' => "1011",
        'C' => "1100",
        'D' => "1101",
        'E' => "1110",
        'F' => "1111",
        _ => "",
    }
}

