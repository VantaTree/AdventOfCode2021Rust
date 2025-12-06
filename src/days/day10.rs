use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/main/10.txt";

#[derive(PartialEq)]
#[derive(Debug)]
enum Brackets{
    ROUND,
    SQUARE,
    CURLY,
    ANGLE
}

fn get_bracket_from_chr(chr:&char) -> Brackets{
    match *chr{
        '('|')' => Brackets::ROUND,
        '['|']' => Brackets::SQUARE,
        '{'|'}' => Brackets::CURLY,
        '<'|'>' => Brackets::ANGLE,
        _ => Brackets::ROUND
    }
}

fn get_chr_from_bracket(bracket:&Brackets) -> char{
    match *bracket{
        Brackets::ROUND =>')',
        Brackets::SQUARE =>']',
        Brackets::CURLY =>'}',
        Brackets::ANGLE =>'>',
        _ => 'k'
    }
}

pub fn run() -> (){

    let char_points = HashMap::from([
        (')', (3, 1)),
        (']', (57, 2)),
        ('}', (1197, 3)),
        ('>', (25137, 4)),
    ]);

    let open_chars = ['(', '[', '{', '<'];
    let close_chars = [')', ']', '}', '>'];

    let mut syntax_error_score = 0;
    let mut completion_scores:Vec<u64> = Vec::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let mut sequence:Vec<Brackets> = Vec::new();
                let mut line_has_error = false;

                for chr in ip.chars().into_iter(){
                    if open_chars.contains(&chr){
                        sequence.push(get_bracket_from_chr(&chr));
                    }else{
                        let last = sequence.pop().unwrap();
                        if last != get_bracket_from_chr(&chr){
                            syntax_error_score += char_points[&chr].0;
                            line_has_error = true;
                            break
                        }
                    }
                }

                if line_has_error || sequence.len() == 0{ continue }

                let mut completion_score: u64 = 0;

                for bracket in sequence.into_iter().rev(){
                    completion_score *= 5;
                    completion_score += char_points[&get_chr_from_bracket(&bracket)].1 as u64;
                }
                // println!("{completion_score}");
                completion_scores.push(completion_score);

            }
        }
    }


    completion_scores.sort();
    let median_score = completion_scores[completion_scores.len()/2];

    println!("PART1 :{syntax_error_score}");
    println!("PART2 :{median_score}");

}
