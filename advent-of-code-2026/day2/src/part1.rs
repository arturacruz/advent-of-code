use crate::Color;

pub fn run(input: &str) {
    let mut distance = 0;
    let mut curr_color = Color::Red;

    for chr in input.chars() {
        let color = Color::from(chr);

        distance += curr_color.get_distance_to(color);
        curr_color = color;
    }

    println!("The robot travelled a distance of {distance}");
}
