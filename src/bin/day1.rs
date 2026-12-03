use std::collections::HashMap;

fn main() {
    let input = std::fs::read_to_string("inputs/1/input.txt").expect("aa");
    println!("{}", part1(&input))
}

fn part1(input: &str) -> i64 {
    let numbers: Vec<i64> = input.lines().map(|line| line.parse().unwrap()).collect();
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for n in &numbers {
        *counts.entry(*n).or_insert(0) += 1;
    }
    let mut pairs: Vec<(i64, usize)> = counts.into_iter().collect();
    //pairs.sort_by(|a,b| b.1.cmp(&a.1));
    pairs.sort_by(|a,b| a.1.cmp(&b.1));
    let top3 = &pairs[..3];
    let mut answer = 1;
    for i in top3 {
        answer *= i.0;
    }
    println!("{:?}", &pairs[..3]);
    return answer as i64;
}