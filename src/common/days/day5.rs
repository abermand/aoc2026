use std::{collections::HashSet, result};

use itertools::Itertools;
use regex;
use rstest::rstest;

use crate::common::days::day5::Instructions::Replace;

const CHARS: &str = "roygbv";

#[derive(Debug, Clone)]
enum Instructions {
    Input(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse_input(input: &str) -> Vec<Instructions> {
    let instructions_reg = regex::regex!(r"\[([^\]]+)\]");
    let mut instructions: Vec<Instructions> = vec![];
    for capture in instructions_reg.captures_iter(input.trim()) {
        let mut inner = String::new();
        capture.expand("$1", &mut inner);
        println!("Inner: '{}'", inner);
        // let inner = inner.as_ref();
        if regex::regex!(r"^[0-9]$").is_match(&inner) {
            println!("  Parse '{inner}'");
            instructions.push(Instructions::Input(inner.parse::<u8>().unwrap()));
        }
        if regex::regex!(r"^\*[0-9]").is_match(&inner) {
            println!("  Parse '{}'", &inner[1..]);

            instructions.push(Instructions::Multiply(inner[1..].parse::<u8>().unwrap()));
        }
        if regex::regex!(r"^/[0-9]").is_match(&inner) {
            instructions.push(Instructions::Divide(inner[1..].parse::<u8>().unwrap()));
        }
        if regex::regex!(r"^[0-9]->[0-9]").is_match(&inner) {
            instructions.push(Replace(
                inner[0..1].parse::<u8>().unwrap(),
                inner[3..4].parse::<u8>().unwrap(),
            ))
        }
        if inner == "oct" {
            instructions.push(Instructions::Octal);
        }
        if inner == "bksp" {
            instructions.push(Instructions::Backspace);
        }
    }
    instructions
}

fn execute_instruction(i: Instructions, x: u32) -> u32 {
    match i {
        Instructions::Input(a) => (10 * x) + (a as u32),
        Instructions::Multiply(a) => x * (a as u32),
        Instructions::Divide(a) => x / (a as u32),
        Instructions::Replace(a, b) => format!("{x}")
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
        Instructions::Octal => format!("{x:o}").parse().unwrap(),
        Instructions::Backspace => x / 10,
    }
}

fn calculate_all_possibilities(instructions: Vec<Instructions>, max_size: usize) -> HashSet<u32> {
    let mut results = HashSet::new();
    results.insert(0);
    for _ in 0..max_size {
        let previous = results.clone();
        for p in previous {
            for ins in &instructions {
                let new_val = execute_instruction(ins.clone(), p);
                results.insert(new_val);
            }
        }
        println!("   Results: {:?}", &results);
    }
    results
}

fn calculate_all_possibilities2(instructions: Vec<Instructions>) -> HashSet<u32> {
    let mut results = HashSet::new();
    results.insert(0);
    loop {
        let previous = results.clone();
        for p in &previous {
            for ins in &instructions {
                let new_val = execute_instruction(ins.clone(), *p);
                if new_val <= 9999u32 {
                    results.insert(new_val);
                }
            }
        }
        println!("   Results: {:?}", &results);
        if results.len() == previous.len() {
            // we did not create any new value -> exit
            break;
        }
    }
    results
}

pub fn part1(input: &str) -> anyhow::Result<()> {
    let instructions = parse_input(&input);
    println!("Instructions {:?}", instructions);
    let outputs = calculate_all_possibilities(instructions, 3);
    println!("Outputs {:?}", outputs);
    let result: u32 = outputs.into_iter().sum();
    println!("Result: {result}");
    Ok(())
}

pub fn part2(input: &str) -> anyhow::Result<()> {
    let instructions = parse_input(&input);
    println!("Instructions {:?}", instructions);
    let outputs = calculate_all_possibilities2(instructions);
    println!("Outputs {:?}", outputs);
    let result: u32 = outputs.into_iter().sum();
    println!("Result: {result}");
    Ok(())
}

#[rstest]
#[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268)]

fn test_part1(#[case] input: &str, #[case] expected: u32) {
    let instructions = parse_input(&input);
    println!("Instructions {:?}", instructions);
    let outputs = calculate_all_possibilities(instructions, 3);
    println!("Outputs {:?}", outputs);
    let result: u32 = outputs.into_iter().sum();
    assert_eq!(result, expected)
}

#[rstest]
#[case("[9] [*9] [/2] [1->9] [oct] [bksp]", 35332647)]

fn test_part2(#[case] input: &str, #[case] expected: u32) {
    let instructions = parse_input(&input);
    println!("Instructions {:?}", instructions);
    let outputs = calculate_all_possibilities2(instructions);
    println!("Outputs {:?}", outputs);
    let result: u32 = outputs.into_iter().sum();
    assert_eq!(result, expected)
}
