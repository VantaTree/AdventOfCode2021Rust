use super::{read_lines, read_file};
use std::collections::HashMap;

const FILENAME:&str = "inputs/example/7.txt";

pub fn run() -> (){

    let data = read_file(FILENAME);
    let crabs = data
        .split(",")
        .into_iter()
        .map(|n| n.parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    let sum:i32 = crabs.iter().sum::<i32>();
    let mode: i32 = mode(&crabs);
    let avg: i32 = sum / crabs.len() as i32;
    let mut min_est:i32 = sum;
    let mut dest: i32 = 0;

    for i in -avg..avg{
        for j in [1, -1]{
            let estimate:i32 = crabs.iter().map(|n| n.abs_diff(avg + i*j) as i32).sum::<i32>();
            if estimate < min_est{
                min_est = estimate;
                dest = avg + i*j;
            }
        }
    }

    
    // println!("CRABS: {:?}", crabs);
    println!("LEN: {}", crabs.len());
    println!("SUM: {sum}");
    println!("AVG: {avg}");
    println!("MODE: {mode}");
    println!("DEST: {dest}");
    println!("MIN ESTIMATE: {min_est}");

}

pub fn run2() -> (){

    let data = read_file(FILENAME);
    let crabs = data
        .split(",")
        .into_iter()
        .map(|n| n.parse::<i32>().unwrap())
        .collect::<Vec<i32>>();

    let sum:i32 = crabs.iter().sum::<i32>();
    let mode: i32 = mode(&crabs);
    let avg: i32 = sum / crabs.len() as i32;
    let mut min_est:i32 = i32::MAX;
    let mut dest: i32 = 0;

    for i in -avg..avg{
        for j in [1, -1]{
            let estimate:i32 = crabs.iter().map(|n| n_sum(n.abs_diff(avg + i*j) as i32)).sum::<i32>();
            if estimate < min_est{
                min_est = estimate;
                dest = avg + i*j;
            }
        }
    }

    
    // println!("CRABS: {:?}", crabs);
    println!("LEN: {}", crabs.len());
    println!("SUM: {sum}");
    println!("AVG: {avg}");
    println!("MODE: {mode}");
    println!("DEST: {dest}");
    println!("MIN ESTIMATE: {min_est}");

}

fn mode(numbers: &Vec<i32>) -> i32 {
    let mut map = HashMap::new();
    for integer in numbers {
        let count = map.entry(integer).or_insert(0);
        *count += 1;
    }

    let max_value = map.values().cloned().max().unwrap_or(0);

    map.into_iter()
        .filter(|&(_, v)| v == max_value)
        .map(|(&k, _)| k)
        .next().unwrap()

}

fn n_sum(n:i32) -> i32{
    n*(n+1) / 2
}