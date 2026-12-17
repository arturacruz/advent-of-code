use std::collections::HashMap;

use advent_of_code_lib::*;

mod part1;
mod part2;

enum Instruction<'a> {
    Define(Vec2),
    From(Vec2, &'a str),
    Between(&'a str, &'a str)
}

fn string_to_vec2(s: &str) -> Vec2 {
    let (x, y) = s.split_once(',').unwrap();
    let (x, y) = (
        x.parse().unwrap(), 
        y.parse().unwrap()
    );
    Vec2::new(x, y)
}

impl<'a> Instruction<'a> {
    pub fn new(line: &'a str) -> (&'a str, Self) {
        let (val, rest) = line.split_once(" is ").unwrap();
        let rest = rest.split_whitespace().collect::<Vec<_>>();

        let typ = match rest[0] {
            "at" => {
                let v = string_to_vec2(rest[1]);
                Instruction::Define(v)
            },
            "between" => Instruction::Between(rest[1], rest[3]),
            _ => {
                let v = string_to_vec2(rest[0]);
                Instruction::From(v, rest[2])
            }
        };

        (val, typ)
    }
}

pub struct Solution<'a> {
    map: HashMap<&'a str, Instruction<'a>>,
    seen: HashMap<&'a str, Vec2>,
}

impl<'a> Solution<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut map = HashMap::new();
        let seen = HashMap::new();

        input
            .lines()
            .map(Instruction::new)
            .for_each(|(v, t)| { map.insert(v, t); });

        Self { map, seen }
    }
}

fn main() {
    let input = get_input(InputType::Input);
    let mut solution = Solution::new(&input); 
    solution.part2();
}
