use std::collections::{HashSet, VecDeque};

use crate::Solution;

impl<'a> Solution<'a> {
    pub fn part2(self) {
        let mut queue = VecDeque::new();

        let mut seen = HashSet::new();
        let mut solved = HashSet::new();

        for button in &self.buttons {
            queue.push_back((0_usize, button));
        }

        while let Some(element) = queue.pop_front() {
            if seen.contains(&element) {
                continue;
            }

            let (n, button) = element;
            let new = button.press(n.to_string(), true);
            let new = new.parse().unwrap();

            seen.insert((n, button));
            solved.insert(new);

            for but in &self.buttons {
                queue.push_back((new, but));
            }
        }

        let sum = solved.iter().sum::<usize>();
        println!("The sum of all possible numbers is {sum}");
    }
}
