use std::{collections::HashMap};

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", solve_input(input));
}

fn solve_input(input: &str) -> String {
    let mut container_ids: Vec<&str> = input.lines().collect();
    container_ids.sort();
    // container_ids.dedup();
    let mut frequency: HashMap<&str, i32> = HashMap::new(); // BtreeMap keeps the map sorted by keys not values, so useless in this context.
    container_ids.iter().for_each(|id| {
        frequency.insert(id, frequency.get(id).unwrap_or(&0)+1);
    });
    
    let mut entries: Vec<_> = frequency.iter().collect();
    entries.sort_by(|a, b| a.1.cmp(b.1));
    
    let answer: i32 = entries[0..3].iter().map(|tuple| tuple.0.parse::<i32>().unwrap()).collect::<Vec<i32>>().iter().product();
    
    return answer.to_string()
}