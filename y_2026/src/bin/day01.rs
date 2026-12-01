use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

const INPUT_FILE: &str = "data_inputs/day01_input.txt";

fn main() {
    let input = fs::read_to_string(INPUT_FILE).expect("could not read input file");
    // println!("{input}");

    let numbers: Vec<i32> = input
        .lines()
        .map(|line| line.parse::<i32>().expect("not a number"))
        .collect();

    println!("len of numbers: {}", numbers.len());
    // let num: i32 = numbers[0];
    // println!("{num}");

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &n in &numbers {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = counts.into_iter().collect();
    pairs.sort_by_key(|a| Reverse(a.1));

    let result_1: i64 = (pairs[0].0 * pairs[1].0 * pairs[2].0).into();
    println!("Result 1: {result_1}");

    let [.., t3, t2, t1] = pairs.as_slice() else {
        panic!("fewer than 3 nums")
    };
    let result_2: i64 = (t3.0 * t2.0 * t1.0).into();
    println!("Result 2: {result_2}");
}
