use std::collections::HashSet;
use std::fs;
use std::time::Instant;

const INPUT_FILE: &str = "data_inputs/day03_input.txt";

fn main() {
    let start = Instant::now();
    let map = fs::read_to_string(INPUT_FILE).expect("could not read input file");
    let width = map.lines().next().expect("empty string map").len();
    let height = map.lines().count();
    println!("map of {} chars, and {height} x {width} size", map.len());

    let mut trees_hashset: HashSet<(usize, usize)> = HashSet::new();
    let mut trees_vec: Vec<(usize, usize)> = Vec::new();

    for (i, line) in map.lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                trees_hashset.insert((i, j));
                trees_vec.push((i, j));
            }
        }
    }
    println!("number of trees: {}", trees_vec.len());

    // --- Part 1 ---

    let mut squares_count: i32 = 0;

    for (idx, &(i, j)) in trees_vec.iter().enumerate() {
        for &(ii, jj) in &trees_vec[idx + 1..] {
            if ii != i {
                break;
            }
            let edge_size = jj - j;
            let bot_left = (i + edge_size, j);
            let bot_right = (i + edge_size, jj);
            if trees_hashset.contains(&bot_left) && trees_hashset.contains(&bot_right) {
                squares_count += 1;
            }
        }
    }

    println!("result 1: {squares_count} - in {:?}", start.elapsed());

    // --- Part 2 ---

    let mut squares_count2: i32 = 0;
    for &(i, j) in &trees_vec {
        let (i, j) = (i as i32, j as i32);
        for &(ii, jj) in &trees_vec {
            let (ii, jj) = (ii as i32, jj as i32);
            if jj < j || ii <= i {
                continue;
            }

            let bot_left = (i + (jj - j), j + (i - ii));
            let bot_right = (ii + (jj - j), jj + (i - ii));
            if bot_left.0 < 0
                || bot_left.1 < 0
                || bot_right.0 < 0
                || bot_right.1 < 0
                || bot_left.0 >= height as i32
                || bot_left.1 >= width as i32
                || bot_right.0 >= height as i32
                || bot_right.1 >= width as i32
            {
                continue;
            }
            let bot_left = (bot_left.0 as usize, bot_left.1 as usize);
            let bot_right = (bot_right.0 as usize, bot_right.1 as usize);

            if trees_hashset.contains(&bot_left) && trees_hashset.contains(&bot_right) {
                squares_count2 += 1;
            }
        }
    }

    println!("result 2: {squares_count2} - in {:?}", start.elapsed());
}
