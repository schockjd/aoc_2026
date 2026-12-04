use std::{collections::HashMap, fs};

fn main() {
    let data = fs::read_to_string("input.txt").expect("Failed to read file");
    let map = data.lines().fold(HashMap::new(), |mut acc, line| {
        *acc.entry(line).or_insert(0) += 1;
        acc
    });
    let mut sorted = map.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|&(_, &count)| count);
    //sorted.reverse();
    let product = sorted[0..3].iter().fold(1, |acc, &(id, &_)| acc * id.parse::<usize>().unwrap());
    println!("Product of the three largest ids: {}", product);
}
