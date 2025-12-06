use super::{read_lines, read_file};
use std::{collections::{HashMap, HashSet}, hash::Hash};

const FILENAME:&str = "inputs/main/14.txt";
const STEPS1:usize = 10; // part 1
const STEPS2:usize = 40; // part 2

// took a little help, hint: store polymer as counted pairs HasMap<(char, char), u64>

pub fn run() -> (){

    let mut polymer:Vec<char> = Vec::new();
    let mut insertion_rules: HashMap<(char, char), char> = HashMap::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {

                if i == 0{
                    polymer = ip.chars().collect::<Vec<char>>();;
                } else if i > 1{
                    let mut splited_line = ip.split(" -> ");
                    let pair = splited_line.next().unwrap().chars().collect::<Vec<char>>();
                    let insert = splited_line.next().unwrap().chars().next().unwrap();

                    insertion_rules.insert((pair[0], pair[1]), insert);
                }

            }
        }
    }

    for step in 0..STEPS1{
        let mut new_polymer:Vec<char> = Vec::from([polymer[0]]);

        for i in 1..polymer.len(){
            if let Some(in_c) = insertion_rules.get(&(polymer[i-1], polymer[i])){
                new_polymer.push(*in_c);
            }
            new_polymer.push(polymer[i]);
        }
        polymer = new_polymer;
    }
    
    let mut chr_frq:HashMap<char, u64> = HashMap::new();
    for chr in polymer.iter(){
        let mut count = chr_frq.entry(*chr).or_insert(0u64);
        *count += 1;
    }

    let mut max_count = 0;
    let mut min_count = u64::MAX;

    for (k, v) in chr_frq.iter(){
        if *v > max_count{
            max_count = *v;
        }
        if *v < min_count{
            min_count = *v;
        }
    }

    println!("{}", max_count-min_count)


}

pub fn run2() -> (){

    let mut polymer_string:Vec<char> = Vec::new();
    let mut insertion_rules: HashMap<(char, char), char> = HashMap::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {

                if i == 0{
                    polymer_string = ip.chars().collect::<Vec<char>>();;
                } else if i > 1{
                    let mut splited_line = ip.split(" -> ");
                    let pair = splited_line.next().unwrap().chars().collect::<Vec<char>>();
                    let insert = splited_line.next().unwrap().chars().next().unwrap();

                    insertion_rules.insert((pair[0], pair[1]), insert);
                }

            }
        }
    }

    let mut polymer:HashMap<(char, char), u64> = HashMap::new();

    for i in 1..polymer_string.len(){
        let count = polymer.entry((polymer_string[i-1], polymer_string[i])).or_insert(0);
        *count += 1;
    }

    for step in 0..STEPS2{

        for (pair, o_count) in polymer.clone(){
            if o_count == 0{ continue }
                if let Some(insert) = insertion_rules.get(&pair){
                    *polymer.get_mut(&pair).unwrap() -= o_count;
                    let count = polymer.entry((pair.0, *insert)).or_insert(0);
                    *count += o_count;
                    let count = polymer.entry((*insert, pair.1)).or_insert(0);
                    *count += o_count;
                }
        }

    }

    let mut chr_frq:HashMap<char, u64> = HashMap::new();
    for (i, (pair, count)) in polymer.iter().enumerate(){
        let frq = chr_frq.entry(pair.0).or_insert(0u64);
        *frq += count;
        }
        let frq = chr_frq.entry(polymer_string[polymer_string.len()-1]).or_insert(0u64);
        *frq += 1;

    let mut max_count = 0;
    let mut min_count = u64::MAX;

    for (k, v) in chr_frq.iter(){
        if *v > max_count{
            max_count = *v;
        }
        if *v < min_count{
            min_count = *v;
        }
    }

    println!("{}", max_count-min_count);
    // println!("{:?}", chr_frq);

}