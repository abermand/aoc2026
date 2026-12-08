use std::result;

use itertools::Itertools;
use regex::Regex;
use rstest::rstest;

const CHARS: &str = "roygbv";

pub fn solve_line(line: &str) -> usize {
    // println!("New line: {line} length {}", &line.len());
    let line_reg = Regex::new(&String::from(format!("^{}", line.replace("?", ".")))).unwrap();
    for size in 1..=line.len() {
        let sub = String::from(&line[0..size]);
        // println!("  Length: {size} sub='{sub}'");
        if let Some(_) = sub.find('?') {
            let indices: Vec<usize> = sub.match_indices("?").map(|i| i.0).collect();
            let permcount = indices.clone().len();
            // println!("    Indices: {:?} perms {permcount}", &indices);
            let perms = CHARS.chars().permutations(permcount);
            for perm in perms {
                let mut sub2: Vec<char> = String::from(&sub).chars().collect();
                // println!("      Sub2: {:?} perm {:?}", &sub2, &perm);
                for i in 0..permcount {
                    sub2[indices[i]] = perm[i];
                }
                let repeat = &sub2
                    .clone()
                    .into_iter()
                    .collect::<String>()
                    .repeat(1 + (line.len() / &sub.len()));
                // println!("      Matching {:?} against {repeat}", &line_reg);
                if line_reg.is_match(repeat) {
                    println!("Match! line={line} size={size}");
                    return size;
                } else {
                    // println!("        No match!");
                }
            }
        } else {
            if line_reg.is_match(&sub.repeat(1 + (line.len() / sub.len()))) {
                println!("Match! line={line} sub={sub}");

                return size;
            }
        }
    }
    println!("NO Match! line={line} size={}", &line.len());
    return line.len();
}

pub fn solve_line2(line: &str) -> usize {
    // println!("\n\n--------\nNew line: {line} length {}", &line.len());
    let chars: Vec<char> = line.chars().collect_vec();
    'size_loop: for size in 1..=line.len() {
        let mut current: Vec<char> = chars.clone().iter().take(size).map(|x| *x).collect();
        // println!("  size={size} sub='{}'", &line[0..size - 1]);
        for i in 0..line.len() {
            let cur = current[i % size];
            // println!("    i={i} cur={cur} char={}", chars[i]);
            match (cur, chars[i]) {
                ('?', '?') => continue,
                ('?', _) => current[i % size] = chars[i], // lock that character in
                (_, '?') => continue,
                (_, _) => {
                    if cur != chars[i] {
                        // won't match
                        // println!("    Won't match! i={i} cur={cur} char={}", chars[i]);
                        continue 'size_loop;
                    }
                }
            }
        }
        // if we reach here, we have a complete match
        // println!(
        //     "MATCH! size={size}, sub={}",
        //     current.iter().map(|x| *x).collect::<String>()
        // );
        return size;
    }
    // println!("NO Match! line={line} size={}", &line.len());
    return line.len();
}

pub fn part1(input: &str) -> anyhow::Result<()> {
    let result: usize = input
        .trim()
        .lines()
        .map(|line| {
            let s1 = solve_line(line.trim());
            let s2 = solve_line2(line.trim());
            if s1 != s2 {
                println!("NAUGHTY ELVES! {line} s1= {s1},s2={s2}");
            }
            s2
        })
        .sum();
    println!("Result: {result}");
    Ok(())
}

pub fn part2(input: &str) -> anyhow::Result<()> {
    let line = input.lines().join("");
    let result = solve_line2(&line);

    println!("Result: {result}");
    Ok(())
}

#[rstest]
#[case("bvb", 2)]
#[case("?yboyg", 5)]
#[case("roryrooy", 8)]
#[case("?ggb?b", 5)]
#[case("????", 1)]
#[case("o?rr???", 4)]
#[case("?", 1)]
#[case("vv??", 1)]
#[case("rgbrgbrgbr", 3)]
#[case("?rv", 2)]
#[case("o??v???y", 5)]
#[case("??bg?v??", 4)]
#[case("??b?????", 1)]
#[case("???", 1)]
#[case("?o?r?", 3)]
#[case("??o???", 1)]
#[case("??", 1)]
#[case("??", 1)]
#[case("o???r", 3)]
#[case("??y?", 1)]
#[case("??bv", 2)]
#[case("????y?o?", 3)]
#[case("?v", 1)]
#[case("?g???", 1)]
#[case("?v??", 1)]
#[case("y??", 1)]
#[case("y?b?b", 3)]
#[case("b??y", 2)]
#[case("b?b?v???", 3)]
#[case("??v?v?", 1)]
#[case("?ovo?", 2)]
#[case("yvb?", 3)]
#[case("???????", 1)]
#[case("?rg???", 2)]
#[case("??b", 1)]
fn test_part1(#[case] input: &str, #[case] expected: usize) {
    let result = solve_line2(&input);
    assert_eq!(result, expected)
}

#[rstest]
#[case(
    "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
    16
)]
fn test_part2(#[case] input: &str, #[case] expected: usize) {
    let result = solve_line(&input);
    assert_eq!(result, expected);
}
