use std::collections::HashMap;

pub fn process(input: &str) -> usize {
    let mut steps = 0;
    let mut sequence = "roygbv".chars().cycle();
    let instructions = input.chars();

    let _ = sequence.next();
    for ins in instructions {
        let mut s = 1;
        // println!("Looking for {}", ins);
        loop {
            let next = sequence.next().unwrap();
            // println!("    next={next} s={s}");
            if next == ins {
                // println!("    Found!");
                break;
            }
            s += 1;
        }
        // println!("Took {s} steps");
        steps += s;
    }

    steps
}

pub fn part1(input: &str) -> anyhow::Result<()> {
    let steps = process(input.trim());
    println!("Result: {steps}");
    Ok(())
}

fn build_distances_map() -> HashMap<(char, char), usize> {
    let letters = "roygbv";
    let mut map = HashMap::new();
    for a in 0..6 {
        for b in 0..6 {
            let ca = letters.as_bytes()[a] as char;
            let cb = letters.as_bytes()[b] as char;
            if a == b {
                map.insert((ca, ca), 6);
            } else if a < b {
                map.insert((ca, cb), (b - a) as usize);
            } else {
                map.insert((ca, cb), (6 - a + b) as usize);
            }
        }
    }
    map
}

fn get_alter_sequence(input: &str) -> usize {
    let input = input.trim();
    // count each letters:
    let mut letters_count: HashMap<char, usize> = HashMap::new();
    for c in input.chars() {
        *letters_count.entry(c).or_insert(0) += 1;
    }
    // now for each letter in sequence, find the furthest letter:
    let mut current_letter = 'r';
    let distances = build_distances_map();
    let mut distance = 0;
    while !letters_count.is_empty() {
        let mut max_dist: usize = 0;
        let mut next_letter = current_letter;
        for c in letters_count.keys() {
            let dist = distances.get(&(current_letter, *c)).unwrap();
            if *dist > max_dist {
                next_letter = *c;
                max_dist = *dist;
            }
        }
        let count = *letters_count.get(&next_letter).unwrap();
        println!("Next Letter {} dist {max_dist} count {count}", next_letter);
        distance += max_dist + 6 * (count - 1);
        println!("    Distance: {distance}");
        letters_count.remove(&next_letter);
        current_letter = next_letter;
    }
    distance
}

pub fn part2(input: &str) -> anyhow::Result<()> {
    let result = get_alter_sequence(&input);
    println!("Result: {result}");
    Ok(())
}

#[test]
fn test_part1() {
    assert_eq!(process("obbvb"), 16);
    assert_eq!(process("roygbv"), 11);
    assert_eq!(process("vbgyor"), 30);
    assert_eq!(process("vvvvvv"), 35);
}

#[test]
fn test_part2() {
    assert_eq!(get_alter_sequence("rybryb"), 32);
    assert_eq!(get_alter_sequence("vrvbvg"), 33);
    assert_eq!(get_alter_sequence("groovyyoyo"), 55);
    assert_eq!(get_alter_sequence("roygbvroygbvroygbv"), 103);
}
