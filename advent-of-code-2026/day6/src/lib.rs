use std::collections::HashMap;

pub struct Graph<'a> {
    pub nodes: HashMap<&'a str, Vec<&'a str>>
}

impl<'a> Graph<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut nodes: HashMap<&str, Vec<&str>> = HashMap::new();

        for line in input.lines() {
            let (id, conns) = line.split_once('-').unwrap();

            for conn_id in conns.split(',') {
                nodes.entry(id).or_default().push(conn_id);
                nodes.entry(conn_id).or_default().push(id);
            }
        }

        Self {
            nodes
        }
    }
}
