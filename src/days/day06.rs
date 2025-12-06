use super::{read_lines, read_file};

const FILENAME:&str = "inputs/main/6.txt";
// const LAST_DAY:usize = 80; // part 1
const LAST_DAY:usize = 256; // part

pub fn run(){

    let data = read_file(FILENAME);
    let initial_state = data
        .split(",")
        .into_iter()
        .map(|n| n.parse::<u8>().unwrap())
        .collect::<Vec<u8>>();

    
    let mut jelly_map:[u64; LAST_DAY+1] = [0; LAST_DAY+1];

    let mut total:u64 = 0;
    
    for i in initial_state{
        jelly_map[(i+1) as usize] += 1;
        jelly_map[(i+3) as usize] += 1;
        total += 2;
    }


    for day in 0..=LAST_DAY{
        let new_jellies = jelly_map[day];
        if new_jellies == 0 {continue}

        for new_day in (day+7..=LAST_DAY).step_by(7){
            if new_day+2 <=LAST_DAY{
                jelly_map[new_day+2] += new_jellies;
            }
            total += new_jellies;
        }
    }

    // println!("{:?}", jelly_map);

    println!("{total}");

}
