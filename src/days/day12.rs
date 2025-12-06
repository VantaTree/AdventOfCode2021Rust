use super::{read_lines, read_file};
use std::collections::{HashMap, HashSet};

const FILENAME:&str = "inputs/example/12.txt";

pub fn run() -> (){

    let mut path_connections:HashMap<String, HashSet<String>> = HashMap::new();

    if let Ok(lines) = read_lines(FILENAME) {
        for line in lines {
            if let Ok(ip) = line {

                let mut splited_line = ip.split("-").into_iter();
                let r1 = splited_line.next().unwrap().to_string();
                let r2 = splited_line.next().unwrap().to_string();

                if r1 != "end" && r2 != "start"{
                    let mut paths1 = path_connections.entry(r1.clone()).or_insert(HashSet::new());
                    paths1.insert(r2.clone());
                }

                if r2 != "end" && r1 != "start"{
                    let mut paths2 = path_connections.entry(r2).or_insert(HashSet::new());
                    paths2.insert(r1);
                }
            }
        }
    }

    // for (k, v) in path_connections.iter(){
    //     println!("{k}: {:?}", v);
    // }

    let mut total_paths:u32 = count_all_paths2(&HashSet::new(), &path_connections, "start", None);

    println!("{total_paths}")


}


fn count_all_paths2(s_paths_visited:&HashSet<String>, path_connections:&HashMap<String, HashSet<String>>, curr:&str, s_cave_vis_twice:Option<&str>) -> u32{

    if curr == "end"{
        return 1
    }

    let mut t_paths:u32 = 0;

    for target in path_connections.get(curr).unwrap(){

        let is_small = is_lower(target);
        let vis_before = s_paths_visited.contains(target);

        let mut s_cave_vis_twice_clone = s_cave_vis_twice.clone();
        if is_small{
            match s_cave_vis_twice{
                Some(s) => {
                    if s == target || vis_before { continue }
                },
                None => {
                    if vis_before{
                        s_cave_vis_twice_clone = Some(target);
                    }
                },
            }
        }

        // println!("{curr} -> {target}");

        let mut new_s_paths = s_paths_visited.clone();
        if is_small{
            new_s_paths.insert(target.clone());
        }
        t_paths += count_all_paths2(&new_s_paths, path_connections, target, s_cave_vis_twice_clone);
    }

    return t_paths
}

fn count_all_paths(s_paths_visited:&HashSet<String>, path_connections:&HashMap<String, HashSet<String>>, curr:&str) -> u32{

    if curr == "end"{
        return 1
    }

    let mut t_paths:u32 = 0;

    for target in path_connections.get(curr).unwrap(){

        
        if is_lower(target) && s_paths_visited.contains(target){ continue }
        // println!("{curr} -> {target}");

        let mut new_s_paths = s_paths_visited.clone();
        if is_lower(target){
            new_s_paths.insert(target.clone());
        }
        t_paths += count_all_paths(&new_s_paths, path_connections, target)
    }

    return t_paths
}

fn is_lower(s:&str) -> bool{

    let total_lower = s.chars().filter(|c| c.is_lowercase()).count();

    if total_lower == s.len(){
        true
    }else{
        false
    }
        
}