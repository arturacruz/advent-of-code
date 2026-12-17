use crate::Solution;

impl<'a> Solution<'a> {
    pub fn part2(&mut self) {
        let res = self.rec("DPKR");
        println!("The barrel (X) coordinates are {}, {}.", res.x, res.y);
    }
}
