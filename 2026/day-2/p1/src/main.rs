use std::{collections::HashMap};

fn main() {
    let input = include_str!("../../input.txt");
    println!("{}", solve_input(input));
}

#[derive(Debug, Clone, Copy)]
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
    let a: Vec<Color> = input.chars().map(|f| COLORS.iter().find(|(key, _)| *key == f).unwrap()).map(|f|f.1).collect();
    dbg!(a);
    return "a".to_string()
}