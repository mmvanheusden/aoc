use std::{collections::HashMap, iter::Map};


fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", solve_input(input));
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const COLORS: [(char, Color); 6] = [
    ('r', Color::Red),
    ('o', Color::Orange),
    ('y', Color::Yellow),
    ('g', Color::Green),
    ('b', Color::Blue),
    ('v', Color::Violet)
];


fn solve_input(input: &str) -> String {
    let ORDER: Vec<Color> = COLORS.iter().map(|c| c.1).collect();
    
    let instructions: Vec<Color> = input.chars().map(|f| COLORS.iter().find(|(key, _)| *key == f).unwrap()).map(|f|f.1).collect();
    // let instructions: Vec<Color> = instructions.into_iter().skip_while(|c| *c != Color::Red).collect(); // Split after the first red.
    dbg!(&instructions);

    let starting_point = &instructions.first().unwrap();

    let mut distances: usize = 0;
    let starting_point_in_order = &ORDER.iter().position(|c| &c == starting_point).unwrap();

    let mut order_iter = ORDER.into_iter().cycle().skip(*starting_point_in_order+1);
    for (i, instruction) in instructions.iter().enumerate() {
        let next_target = order_iter.next().unwrap(); // unwrap because it is a cycle, so always Some.
        let journey_ahead = instructions.clone().split_off(i);
        // dbg!(&journey_ahead, &next_target);
        let distance_to_target: Vec<_> = journey_ahead.into_iter().take_while(|h| {
            h != &next_target
        }).collect();

        println!("Currently on color: {:?}, travelling to {:?}, which takes {:?} steps", instruction, next_target, distance_to_target.len());
        distances += distance_to_target.len();
        dbg!(distance_to_target.len());
    }
    dbg!(distances);

    
    return "a".to_string()
}
// 72111: too high