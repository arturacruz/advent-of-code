use advent_of_code_lib::*;

mod part1;
mod part2;

#[derive(Clone, Copy)]
enum Color {
    Red    = 1,
    Orange = 2,
    Yellow = 3,
    Green  = 4,
    Blue   = 5,
    Violet = 6
}

impl Color {
    pub fn from(chr: char) -> Self {
        match chr {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            o => panic!("Invalid color: {o}")
        }
    }

    pub fn get_distance_to(self, rhs: Color) -> isize {
        let dist = rhs as isize - self as isize;
        if dist <= 0 {
            dist + 6
        } else {
            dist
        }
    }
}

fn main() {
    let input = get_input(InputType::Input);
    let input = input.trim();
    part2::run(input);
}
