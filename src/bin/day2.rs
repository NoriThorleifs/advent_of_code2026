fn main() {
    let input = std::fs::read_to_string("inputs/2/input.txt").expect("aa");
    println!("{}", part2(&input))
}

fn part1(input: &str) -> i32 {
    
    let mut pos = 0;
    let mut total = 0;
    let instructions = input.trim().chars();
    for i in instructions {
        let steps_to = advance(&i, &pos,0);
        pos = (pos + steps_to) % 6;
        total += steps_to;
    }
    return total;
}

fn part2(input: &str) -> i32 {
    
    let mut pos = 0;
    let mut total = 0;
    let optimized_order= ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut instructions: Vec<char>  = input.trim().chars().collect();
    instructions.sort_by_key(|c| optimized_order.iter().position(|o| o == c));
    
    for i in instructions {
        let steps_to = advance(&i, &pos,0);
        pos = (pos + steps_to) % 6;
        total += steps_to;
    }
    return total;
}

fn advance(target: &char, pos: &i32, depth: i32) -> i32 {
    // overflow defence
    if depth > 1000000 {
        println!("fix your shit, retard!");
        return 0;
    }
    let pattern = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut c_pos = *pos;
    let mut tot: i32 = 0;
    c_pos += 1;
    tot += 1;
    if c_pos >= 6 {
        c_pos %= 6;
    }
    let curr = pattern[c_pos as usize];
    if *target == curr {
        return tot;
    } else {
        return tot + advance(target, &(c_pos), depth + 1);
    }
}