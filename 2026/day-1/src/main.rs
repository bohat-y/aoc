use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("./input.txt").expect("failed");

    let mut numbers: Vec<i64> = Vec::new();

    let mut counts = HashMap::new();

    for line in input.lines() {
        if let Ok(n) = line.trim().parse() {
            numbers.push(n);
            *counts.entry(n).or_insert(0) += 1;
        }
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|pair| pair.1);
    sorted.reverse();

    let mut output_1: i64 = 1;
    for &(n, _) in sorted.iter().take(3) {
        output_1 *= n;
    }

    println!("{:?}", output_1);

    let mut output_2: i64 = 1;
    for &(n, _) in sorted.iter().rev().take(3) {
        output_2 *= n;
    }

    println!("{:?}", output_2);
}
