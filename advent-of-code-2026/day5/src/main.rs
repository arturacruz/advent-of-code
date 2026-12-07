use advent_of_code_lib::*;

mod part1;
mod part2;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
pub enum Button<'a> {
    Add(&'a str),
    Mul(usize),
    Div(usize),
    Replace(&'a str, &'a str),
    Oct,
    Bksp
}

impl<'a> Button<'a> {
    pub fn new(txt: &'a str) -> Self {
        let txt = &txt[1..txt.len() - 1];
        if txt == "oct" {
            Button::Oct
        } else if txt == "bksp" {
            Button::Bksp
        } else if let Some(num) = txt.strip_prefix('/') {
            Button::Div(num.parse().unwrap())
        } else if let Some(num) = txt.strip_prefix('*') {
            Button::Mul(num.parse().unwrap())
        } else if let Some((a, b)) = txt.split_once("->") {
            Button::Replace(a, b)
        } else {
            Button::Add(txt)
        }
    }

    pub fn press(&self, mut display: String, clamp: bool) -> String {
        let backup = display.clone();

        match self {
            Button::Replace(a, b) => display = display.replace(a, b),
            Button::Add(n) => display.push_str(n),
            Button::Div(n) => {
                let num = display.parse::<usize>().unwrap();
                display = format!("{}", num / n);
            },
            Button::Mul(n) => {
                let num = display.parse::<usize>().unwrap();
                display = format!("{}", num * n);
            },
            Button::Bksp => {
                if display.len() == 1 {
                    display = "0".to_string();
                } else {
                    display.pop();
                }
            },
            Button::Oct => display = format!("{:o}", display.parse::<isize>().unwrap())
        };

        let res = display.to_string();
        if !clamp || res.len() <= 4 {
            res
        } else {
            backup
        }
    }
}

pub struct Solution<'a> {
    buttons: Vec<Button<'a>>
}

impl<'a> Solution<'a> {
    pub fn new(input: &'a str) -> Self {
        let buttons = input
            .split_whitespace()
            .filter(|b| !b.is_empty())
            .map(Button::new)
            .collect();

        Self { buttons }
    }
}

fn main() {
    let input = get_input(InputType::Input);
    let solution = Solution::new(&input);
    solution.part2();
}
