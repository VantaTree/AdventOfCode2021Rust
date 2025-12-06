use super::{read_lines};
use std::collections::HashSet;

const FILENAME:&str = "inputs/example/4.txt";

pub fn run() -> (){

    let mut grids:Vec<Vec<Vec<i32>>> = Vec::new();
    let mut number_order: Vec<i32> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        let mut grid:Vec<Vec<i32>> = Vec::new();

        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {
                
                if i == 0{
                    number_order = ip
                    .split(",")
                    .into_iter()
                    .map(|n| n.parse::<i32>().unwrap() + 1)
                    .collect::<Vec<i32>>();
                    
                }else if i != 1 && ip == "" {
                    grids.push(grid);
                    grid = Vec::new();
                } else if i != 1{

                    let mut row = ip.split_whitespace()
                        .map(str::parse::<i32>)
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap();

                    for i in 0..row.len(){
                        row[i] += 1;
                    }

                    grid.push(row);
                }
            }
        }
        grids.push(grid);
    }

    let mut winning_index:Option<usize> = None;
    let mut last_call = 0;

    // for grid in grids.iter(){
    //     for row in grid.iter(){
    //         println!("{:?}", row)
    //     }
    //     println!("")
    // }
    // return ();

    for (i, num) in number_order.into_iter().enumerate(){

        last_call = num;

        for (gid, grid) in grids.iter_mut().enumerate(){

            for row in grid.iter_mut(){
                
                match row.iter().position(|&r| r == num){
                    Some(index) => {row[index] *= -1},
                    None => {}
                }
                
            }

            if i >= 5{
    
                for x in 0..5{
                    let check = grid[x].iter().filter(|&n| *n<0 ).count();
                    if check == 5{
                        winning_index = Some(gid);
                        break;
                    }

                    let check = grid.iter().filter(|&n| n[x]<0 ).count();
                    if check == 5{
                        winning_index = Some(gid);
                        break;
                    }
                }
            }
            if winning_index != None{ break }
        }
        if winning_index != None{ break }
    }

    let mut unmarked_sum = 0;

    for row in grids[winning_index.unwrap()].iter(){
        for num in row.iter(){
            if *num > 0{
                unmarked_sum += num -1
            }
        }
    }

    println!("{}*{}={}", unmarked_sum, last_call-1, unmarked_sum*(last_call-1))

    
}

pub fn run2() -> (){

    let mut grids:Vec<Vec<Vec<i32>>> = Vec::new();
    let mut number_order: Vec<i32> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        // Consumes the iterator, returns an (Optional) String
        let mut grid:Vec<Vec<i32>> = Vec::new();

        for (i, line) in lines.enumerate() {
            if let Ok(ip) = line {
                
                if i == 0{
                    number_order = ip
                    .split(",")
                    .into_iter()
                    .map(|n| n.parse::<i32>().unwrap() + 1)
                    .collect::<Vec<i32>>();
                    
                }else if i != 1 && ip == "" {
                    grids.push(grid);
                    grid = Vec::new();
                } else if i != 1{

                    let mut row = ip.split_whitespace()
                        .map(str::parse::<i32>)
                        .collect::<Result<Vec<_>, _>>()
                        .unwrap();

                    for i in 0..row.len(){
                        row[i] += 1;
                    }

                    grid.push(row);
                }
            }
        }
        grids.push(grid);
    }

    let mut winning_index:Option<usize> = None;
    let mut last_call = 0;
    let mut boards_won: HashSet<usize> = HashSet::new();

    for (i, num) in number_order.into_iter().enumerate(){

        last_call = num;

        for (gid, grid) in grids.iter_mut().enumerate(){

            if boards_won.contains(&gid){continue}

            for row in grid.iter_mut(){
                
                match row.iter().position(|&r| r == num){
                    Some(index) => {row[index] *= -1},
                    None => {}
                }
            }

            if i >= 5{
    
                for x in 0..5{
                    let check = grid[x].iter().filter(|&n| *n<0 ).count();
                    if check == 5{
                        boards_won.insert(gid);
                        winning_index = Some(gid);
                        break;
                    }
                    
                    let check = grid.iter().filter(|&n| n[x]<0 ).count();
                    if check == 5{
                        boards_won.insert(gid);
                        winning_index = Some(gid);
                        break;
                    }
                }
            }
        }
        if boards_won.len() == grids.len(){
            break
        }
    }

    let mut unmarked_sum = 0;

    for row in grids[winning_index.unwrap()].iter(){
        for num in row.iter(){
            if *num > 0{
                unmarked_sum += num -1
            }
        }
    }

    println!("{}*{}={}", unmarked_sum, last_call-1, unmarked_sum*(last_call-1))

    
}
