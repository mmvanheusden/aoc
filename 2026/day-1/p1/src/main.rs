use std::collections::HashMap;

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", solve_input(input));
}

fn solve_input(input: &str) -> &str {
    let mut container_ids: Vec<&str> = input.lines().collect();
    container_ids.sort();
    // container_ids.dedup();
    let mut frequency: HashMap<&str, i32> = HashMap::new();
    container_ids.iter().for_each(|id| {
        frequency.insert(id, frequency.get(id).unwrap_or(&0)+1);
    });
    
    dbg!(frequency);
    
    
    return "a"
}
