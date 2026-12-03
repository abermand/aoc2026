use std::{cmp::Ordering, collections::HashMap};

use itertools::Itertools;

fn process(input: &str, sorter: fn(u32, u32) -> Ordering) -> u64 {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for num in input.trim().lines() {
        *counts.entry(num).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .sorted_by(|a, b| sorter(a.1, b.1))
        .take(3)
        .fold(1, |acc, a| acc * a.0.parse::<u64>().unwrap())
}

pub fn part1(input: &str) -> anyhow::Result<()> {
    let result = process(input, |a, b| b.cmp(&a));
    println!("Result: {result}");
    Ok(())
}

pub fn part2(input: &str) -> anyhow::Result<()> {
    let result = process(input, |a, b| a.cmp(&b));
    println!("Result: {result}");
    Ok(())
}

#[test]
fn test_part1() {
    assert_eq!(
        process(
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
            |a, b| b.cmp(&a)
        ),
        186276
    );
}

#[test]
fn test_part2() {
    assert_eq!(
        process(
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
            |a, b| a.cmp(&b)
        ),
        193050
    );
}
