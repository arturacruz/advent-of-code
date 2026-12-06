use crate::{Color, Solution};

impl Solution {
    pub fn get_minimum_instructions(barcode: &[Color]) -> usize {
        'outer: for inst in 1..=barcode.len() {
            let mut slots = vec![Color::Unknown; inst];

            for (i, &color) in barcode.iter().enumerate() {
                if color == Color::Unknown {
                    continue;
                }

                let slot = &mut slots[i % inst];
                if *slot != Color::Unknown && *slot != color {
                    continue 'outer;
                }

                *slot = color;
            }

            return inst;
        }

        0
    }

    pub fn part1(self) {
        let instructions = self.barcodes.iter()
            .map(|c| Self::get_minimum_instructions(c))
            .sum::<usize>();
        
        println!("The total number of required instructions is {instructions:?}");
    }
}

