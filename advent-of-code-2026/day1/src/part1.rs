use std::collections::HashMap;

pub fn run(input: String) { 
    let mut map: HashMap<&str, usize> = HashMap::new();

    input.lines()
        .for_each(|l| *map.entry(l).or_default() += 1);

    let mut items = map
        .into_iter()
        .collect::<Vec<_>>();

    items.sort_by_key(|a| a.1);
    items.reverse();

    let res = items.get(0..3)
        .unwrap()
        .iter()
        .map(|n| n.0)
        .map(|n| n.parse::<usize>().unwrap())
        .product::<usize>();

    println!("The three most common IDs multiplied are equal to {res}.")
}
