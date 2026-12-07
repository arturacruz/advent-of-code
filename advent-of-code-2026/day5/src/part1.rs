use crate::Solution;

impl<'a> Solution<'a> {
    fn target_part1(&self, n: usize, target: usize, presses: usize) -> bool {
        if presses > 3 {
            return false;
        } else if n == target {
            return true;
        }

        for button in &self.buttons {
            let n = format!("{n}");
            let n = button.press(n, false).parse().unwrap();
            if self.target_part1(n, target, presses + 1) {
                return true;
            }
        }
        
        false
    }

    pub fn part1(self) {
        let sum = (0..1000_usize)
            .filter(|i| self.target_part1(0, *i, 0))
            .sum::<usize>();

        println!("The sum of all possible numbers is {sum}");
    }
}
