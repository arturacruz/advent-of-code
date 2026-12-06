use std::fmt::Debug;

use advent_of_code_lib::*;

mod part1;
mod part2;

#[derive(PartialEq, Eq, Clone, Copy, Hash)]
pub enum Color {
    Red, Orange, Yellow, Green, Blue, Violet, Unknown
}


impl Debug for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
            Self::Unknown => '?'
        };
        write!(f, "{c}")
    }
}

pub struct Solution {
    barcodes: Vec<Vec<Color>>
}

impl Solution {
    pub fn new(input: String) -> Self {
        let barcodes = input.lines()
            .map(|line| line.chars()
                .map(|c| match c {
                    'r' => Color::Red,
                    'o' => Color::Orange,
                    'y' => Color::Yellow,
                    'g' => Color::Green,
                    'b' => Color::Blue,
                    'v' => Color::Violet,
                    '?' => Color::Unknown,
                    o => panic!("invalid color: {o}")
                })
                .collect())
            .collect();

        Self { 
            barcodes
        }
    }
}

fn main() {
    let input = get_input(InputType::Input);
    let solution = Solution::new(input);
    solution.part2();
}
