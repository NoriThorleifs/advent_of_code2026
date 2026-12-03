use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("inputs/3/input.txt").expect("aa");
    println!("{}", part1(&input))
}

fn part1(input: &str) -> i64 {
    let lines: Vec<&str> = input.lines().collect();
    let mut matrix: Vec<Vec<char>> = Vec::new();
    for l in lines {
        matrix.push(l.trim().chars().collect());
    }

    let height = matrix.len();
    let width = matrix.first().unwrap().len();
    for i in 0..height {
        for j in 0..width {
            if matrix[i][j] == '#' {
                // see if there's another # in the width
                if j == width -1{
                    continue;
                } 
                let sub = matrix[i][j+1..width].to_vec();
                if !sub.contains(&'#'){
                    continue;
                }
                // there's another tree in the width. figure out if there's another tree at same distance in height and height+width
            } else if matrix[i][j] == '.' {
                do_the_thing(i, j);
            } else {
                println!("adfweuoweuqio");
            }
        }
    }
    return 67;
}

fn do_the_thing(i: usize, j: usize){
    return;
}