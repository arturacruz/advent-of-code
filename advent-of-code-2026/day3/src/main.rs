use advent_of_code_lib::*;

mod part1;
mod part2;

pub struct Solution {
    map: Vec<Vec<Cell>>,
    trees: Vec<(usize, usize)>,
    len: usize,
}

impl Solution {
    pub fn new(input: String) -> Self {
        let mut trees = Vec::new();
        let map = input
            .lines()
            .enumerate()
            .map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .map(|(x, c)| match c {
                        '#' => {
                            trees.push((x, y));
                            Cell::Tree
                        }
                        '.' => Cell::Empty,
                        o => panic!("Invalid character: {o}"),
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        let (width, height) = (map[0].len(), map.len());
        let len = width.min(height);

        Self {
            map,
            trees,
            len,
        }
    }
}
    
#[derive(Debug, PartialEq)]
pub enum Cell {
    Tree,
    Empty,
}

fn main() {
    let input = get_input(InputType::Input);
    let solution = Solution::new(input);
    solution.part2();
}
