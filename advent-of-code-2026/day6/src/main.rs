use advent_of_code_lib::*;
use day6::Graph;

mod part1;
mod part2;

pub struct Solution<'a> {
    graph: Graph<'a>
}

impl<'a> Solution<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            graph: Graph::new(input)
        }
    }
}

fn main() {
    let input = get_input(InputType::Input);
    let solution = Solution::new(&input);
    solution.part1();
}
