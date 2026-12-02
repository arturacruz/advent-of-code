use crate::Color;

pub fn run(input: &str) {
    let mut distance = 0;
    let mut curr_color = Color::Red;

    let mut colors = input.chars()
        .map(Color::from)
        .collect::<Vec<_>>();

    colors.sort_by_key(|c| curr_color.get_distance_to(*c));
    colors.reverse();

    for color in colors {
        distance += curr_color.get_distance_to(color);
        curr_color = color;
    }

    println!("The robot travelled a distance of {distance}");
}
