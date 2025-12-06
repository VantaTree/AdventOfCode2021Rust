use super::{read_lines};

const FILENAME:&str = "inputs/main/3.txt";
const BIT_LENGTH:usize = 12;

pub fn run() -> (){

    // let mut common_bits:[Vec<char>; BIT_LENGTH];
    let mut common_bits:[Vec<char>; BIT_LENGTH] = std::array::from_fn(|_| Vec::new());
    // for i in 0..BIT_LENGTH{
    //     common_bits[i] = Vec::new();
    // }

    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        for line in lines {
            if let Ok(ip) = line {

                for (i, bit) in ip.chars().enumerate() {
                    common_bits[i].push(bit)
                }
            }
        }
    }

    let mut epsilon_rate:[&str; BIT_LENGTH] = std::array::from_fn(|_| "0");
    let mut gamma_rate:[&str; BIT_LENGTH] = std::array::from_fn(|_| "0");

    for i in 0..BIT_LENGTH{
        let ones = common_bits[i].iter().filter(|&n| *n == '1').count();
        let zeros = common_bits[i].iter().filter(|&n| *n == '0').count();

        epsilon_rate[i] = if ones > zeros{"1"} else {"0"};
        gamma_rate[i] = if ones < zeros{"1"} else {"0"};
    }

    let gamma = gamma_rate.join("");
    let epsilon = epsilon_rate.join("");

    println!("{:?}", isize::from_str_radix(&gamma, 2).unwrap() * isize::from_str_radix(&epsilon, 2).unwrap())
    
}

pub fn run2() -> (){

    let mut common_bits:Vec<Vec<char>> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {
                common_bits.push(ip.chars().into_iter().collect())
            }
        }
    }

    let mut common_bits2 = common_bits.clone();

    for i in 0..BIT_LENGTH{
        let ones = common_bits.iter().filter(|&n| n[i] == '1').count();
        let zeros = common_bits.iter().filter(|&n| n[i] == '0').count();

        let ones2 = common_bits2.iter().filter(|&n| n[i] == '1').count();
        let zeros2 = common_bits2.iter().filter(|&n| n[i] == '0').count();

        let check_ox = if ones >= zeros {'1'} else {'0'};
        let check_co2 = if ones2 < zeros2 {'1'} else {'0'};

        if common_bits.len() > 1{
            common_bits.retain(|bit| bit[i] == check_ox);
        }

        if common_bits2.len() > 1{
            common_bits2.retain(|bit| bit[i] == check_co2);
        }


    }

    println!("{:?}", &common_bits);
    println!("{:?}", &common_bits2);
    println!("{}", i32::from_str_radix(&common_bits[0].iter().collect::<String>(), 2).unwrap() * i32::from_str_radix(&common_bits2[0].iter().collect::<String>(), 2).unwrap())
    
}



// 4030301 wrong