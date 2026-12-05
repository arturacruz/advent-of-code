use crate::*;

impl Solution {
    pub fn part1(self) {
        let mut squares = 0;
        for (x, y) in self.trees {
            for i in 1..self.len {
                let new_x = x + i;
                let new_y = y + i;

                if new_x >= self.len || new_y >= self.len {
                    break;
                }

                let (x1, y1) = (new_x, y);
                let (x2, y2) = (x, new_y);
                let (x3, y3) = (new_x, new_y);

                if self.map[y3][x3] == Cell::Tree && self.map[y2][x2] == Cell::Tree && self.map[y1][x1] == Cell::Tree {
                    squares += 1;
                }
            }
        }

        println!("The amount of squares in the map is {squares}.");
    }
}
