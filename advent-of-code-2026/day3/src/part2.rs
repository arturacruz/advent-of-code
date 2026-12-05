use std::collections::HashSet;

use crate::*;
impl Solution {
    pub fn part2(self) {
        let mut seen = HashSet::new();
        let mut squares = 0;
        for tree in &self.trees {
            let tree = Vec2::from(*tree);
            for other in &self.trees {
                let other = Vec2::from(*other);
                if other == tree || other.x < tree.x || other.y < tree.y {
                    continue;
                }

                let diff = (tree.sub(&other)).rotated_90_deg();
                let p1 = tree.add(&diff);
                let p2 = other.add(&diff);

                if let Some(t) = p1.index_at(&self.map) && *t == Cell::Tree &&
                    let Some(t) = p2.index_at(&self.map) && *t == Cell::Tree {
                        let mut sqr = [p1, p2, tree.clone(), other];
                        sqr.sort();
                        if !seen.contains(&sqr) {
                            squares += 1;
                            seen.insert(sqr);
                        }
                }
            }
        }

        println!("The amount of squares in the map is {squares}.");
    }
}
