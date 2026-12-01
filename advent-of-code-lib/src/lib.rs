use std::{fs, ops::Add};

pub enum InputType {
    Input, Test
}

pub fn get_input(ty: InputType) -> String {
    let path = match ty {
        InputType::Test => "assets/test.txt",
        InputType::Input => "assets/input.txt"
    };
    fs::read_to_string(path).expect("Input file not found")
}

pub fn parse_number(s: &str) -> i64 {
    s.parse().expect("Failed to parse into i64.")
}

pub struct Vec2 {
    pub x: isize,
    pub y: isize
}

impl Vec2 {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn is_in_bounds(&self, (x, y): (usize, usize)) -> bool {
        self.x >= 0 && self.y >= 0 && self.x < x as isize && self.y < y as isize
    }
}

impl Add for Vec2 {
    type Output = Self;
    
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl From<(isize, isize)> for Vec2 {
    fn from((x, y): (isize, isize)) -> Self {
        Self::new(x, y)
    }
}

impl From<(usize, usize)> for Vec2 {
    fn from((x, y): (usize, usize)) -> Self {
        let (x, y) = (x as isize, y as isize);
        Self::new(x, y)
    }
}
