use crate::{Color, Solution};

impl Solution {
    pub fn part2(self) {
        let barcode = self.barcodes.iter().flatten().copied().collect::<Vec<Color>>();
        let instructions = Self::get_minimum_instructions(&barcode);
        println!("The total number of required instructions is {instructions:?}");
    }
}
