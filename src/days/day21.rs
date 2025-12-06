use super::{read_lines, read_file};
use core::time;
use std::{collections::{HashMap, HashSet}, hash::Hash, clone};

const FILENAME:&str = "inputs/example/21.txt";

#[derive(Debug, Clone)]
struct Player{
    pos: usize,
    score: usize
}

const BOARD_LEN:usize = 10;

pub fn run() -> (){

    let mut player_1:Player = Player{pos:0, score:0};
    let mut player_2:Player = Player{pos:0, score:0};

    let mut die:usize = 0;
    let mut die_rolls:usize = 0;

    if let Ok(lines) = read_lines(FILENAME){

        for (i, text) in lines.enumerate(){
            if let Ok(ip) = text{
                let num = ip.chars().last().unwrap().to_digit(10).unwrap() as usize;
                if i == 0{
                    player_1.pos = num-1;
                } else {
                    player_2.pos = num-1;
                }
            }
        }
    }

    loop{

        player_1.pos += roll_die_1(&mut die, &mut die_rolls);
        player_1.pos %= BOARD_LEN;
        player_1.score += player_1.pos+1;

        if player_1.score >= 1000{ break }

        player_2.pos += roll_die_1(&mut die, &mut die_rolls);
        player_2.pos %= BOARD_LEN;
        player_2.score += player_2.pos+1;

        if player_2.score >= 1000{ break }
    }

    let numd = std::cmp::min(player_1.score, player_2.score) * die_rolls;
    // println!("rolls:{die_rolls}\n p1:{}\n p2:{}", player_1.score, player_2.score);
    println!("{numd}");
    
}


pub fn run2() -> (){

    let mut player_1:Player = Player{pos:0, score:0};
    let mut player_2:Player = Player{pos:0, score:0};

    let mut die_size:usize = 3;

    if let Ok(lines) = read_lines(FILENAME){

        for (i, text) in lines.enumerate(){
            if let Ok(ip) = text{
                let num = ip.chars().last().unwrap().to_digit(10).unwrap() as usize;
                if i == 0{
                    player_1.pos = num-1;
                } else {
                    player_2.pos = num-1;
                }
            }
        }
    }

    let (p1w, p2w) = die_roller(player_1, player_2);

    println!("Player 1 wins: {}, Player 2 Wins: {}", p1w, p2w);
    println!("{}", std::cmp::max(p1w, p2w));
    
}

fn die_roller(p1:Player, p2:Player) -> (usize, usize){

    // stop case
    // if p1.score >= 21{
    //     return (1, 0)
    // } else if p2.score >= 21{
    //     return (0, 1)
    // }

    // prune case
    if p1.score+1+2+3 > p2.score+10+9+8{
        return (1, 0)
    } else if p2.score+1+2+3 > p1.score+10+9+8{
        return (0, 1)
    }

    let mut p1w:usize = 0;
    let mut p2w:usize = 0;

    for d1 in 1..=3{
        let mut p1_c = p1.clone();
        p1_c.pos += d1;
        p1_c.pos %= BOARD_LEN;
        p1_c.score += p1_c.pos+1;
        if p1_c.score >= 21{
            p1w += 1;
            continue;
        }

        for d2 in 1..=3{
            let mut p2_c = p2.clone();
            p2_c.pos += d2;
            p2_c.pos %= BOARD_LEN;
            p2_c.score += p2_c.pos+1;
            if p2_c.score >= 21{
                p2w += 1;
                continue;
            }
            let (p1w_o, p2w_o) = die_roller(p1_c.clone(), p2_c);
            // println!("{} + {}", p1w, p1w_o);
            // println!("{} + {}\n", p2w, p2w_o);
            p1w += p1w_o;
            p2w += p2w_o;
            // 444356092776315        # ex p1
            // 341960390180808        # ex p2
            // 18446744073709551615   # usize::MAX
            // 218837978263024718418  # 2*3^21
        }
    }

    (p1w, p2w)
}

fn roll_die_1(die:&mut usize, die_rolls:&mut usize) -> usize{

    let mut sum:usize = 0;

    for _ in 0..3{
        sum += *die + 1;
        *die += 1;
        *die %= 100;
    }
    *die_rolls += 3;

    sum
}
