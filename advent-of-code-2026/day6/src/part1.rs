use std::collections::{HashMap, VecDeque};

use crate::Solution;

impl<'a> Solution<'a> {
    pub fn part1(&self) {
        let mut max_distances = HashMap::new();

        for node in self.graph.nodes.keys() {
            let mut distances = HashMap::new();
            let mut queue = VecDeque::new();
            distances.insert(node, 0_usize);
            queue.push_back(node);

            let mut max_dist = 0;

            while let Some(id) = queue.pop_front() {
                for conn in self.graph.nodes.get(id).unwrap() {
                    if !distances.contains_key(conn) {
                        let dist = distances.get(id).unwrap() + 1;
                        max_dist = dist.max(max_dist);
                        distances.insert(conn, dist);
                        queue.push_back(conn);
                    }
                }
            }

            max_distances.insert(node, max_dist);
        }

        let radius = max_distances.values().min().unwrap();
        
        let id = **max_distances.iter()
            .find(|(_, dist)| *dist == radius)
            .unwrap()
            .0;

        println!("The id of the light in the middle of the grid is {id}");
    }
}
