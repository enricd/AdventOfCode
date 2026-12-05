use std::collections::HashMap;
use std::fs;

const INPUT_FILE: &str = "data_inputs/day02_input.txt";

fn main() {
    let waypoints = fs::read_to_string(INPUT_FILE).expect("could not read input file");
    let waypoints = format!("r{}", waypoints.trim());
    // println!("{waypoints}");

    let map_pos_dist = HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
    let mut result1: i32 = 0;

    for (a, b) in waypoints.chars().zip(waypoints.chars().skip(1)) {
        let a_n = map_pos_dist[&a];
        let mut b_n = map_pos_dist[&b];
        if b_n <= a_n {
            b_n += 6;
        }
        result1 += b_n - a_n;
    }

    println!("result 1: {result1}");

    // ---- Part 2 ----

    let mut pos_counts: HashMap<char, i32> = HashMap::new();

    for c in waypoints.chars() {
        *pos_counts.entry(c).or_insert(0) += 1;
    }

    println!("{pos_counts:#?}");
    // println!("r count: {}", pos_counts.get(&'r').copied().unwrap_or(0));

    let mut colors: Vec<char> = pos_counts.keys().copied().collect();

    let mut curr_color: char = 'r';
    let mut result2: i32 = (pos_counts[&curr_color] - 1) * 6;
    colors.retain(|&c| c != curr_color);

    while !colors.is_empty() {
        println!("---");
        println!("{curr_color} {}", pos_counts[&curr_color]);

        let mut largest_color_dist = ('x', 0);
        for &color in &colors {
            let colors_dist: i32 = if map_pos_dist[&color] < map_pos_dist[&curr_color] {
                (map_pos_dist[&color] + 6) - map_pos_dist[&curr_color]
            } else {
                map_pos_dist[&color] - map_pos_dist[&curr_color]
            };

            if colors_dist > largest_color_dist.1 {
                largest_color_dist = (color, colors_dist);
            }
        }

        println!("{curr_color} --> {}", largest_color_dist.0);
        result2 += largest_color_dist.1;
        colors.retain(|&c| c != largest_color_dist.0);
        curr_color = largest_color_dist.0;
        result2 += (pos_counts[&curr_color] - 1) * 6;
        // println!("{curr_color}");
    }

    println!("result2: {result2}");
}
