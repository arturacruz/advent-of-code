use advent_of_code_lib::Vec2;

use crate::{Instruction, Solution};

impl<'a> Solution<'a> {
    pub fn rec(&mut self, coord: &'a str) -> Vec2 {
        if let Some(v) = self.seen.get(coord) {
            return v.clone();
        }

        let inst = match self.map.get(coord) {
            Some(k) => k,
            None => panic!("could not find {coord}")
        };

        let res = match inst {
            Instruction::Define(v) => v.clone(),
            Instruction::From(v, c) => v.clone() + self.rec(c),
            Instruction::Between(a, b) => {
                let (a, b) = (*a, *b);
                (self.rec(a) + self.rec(b)) / 2
            }
        };

        let _ = self.seen.insert(coord, res.clone());
        res
    }

    pub fn part1(&mut self) {
        let res = self.rec("SHOVEL");
        println!("The shovel coordinates are {}, {}.", res.x, res.y);
    }
}
