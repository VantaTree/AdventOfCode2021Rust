#![ allow(unused)]

use days::day21;
mod days;

fn main() -> (){
    // println!("Part 1:");
    // day21::run();
    println!("Part 2:");
    day21::run2();
}

// fn create_txt_file(){

//     for num in 1..=25{
//         let ex_path = format!("inputs/example/{}.txt", num);
//         let main_path = format!("inputs/main/{}.txt", num);
//         File::create(&ex_path).expect("create failed");
//         File::create(&main_path).expect("create failed");
//     }

// }