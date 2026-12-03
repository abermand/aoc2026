use rstest::rstest;
use std::collections::HashMap;

fn parse_input(input: &str) -> (HashMap<(usize, usize), ()>, usize, usize) {
    let mut map = HashMap::new();
    let mut i: usize = 0;
    let mut j: usize;
    let lines = input.trim().lines();
    let mut width = 0;
    let mut height = 0;
    for line in lines {
        j = 0;
        height += 1;
        if width == 0 {
            width = line.len();
        }
        for c in line.trim().chars() {
            if c == '#' {
                map.insert((i, j), ());
            }
            j += 1;
        }
        i += 1;
    }
    println!("MAP:\n {:?}", map.keys());
    (map, width, height)
}

fn count_squares(map: HashMap<(usize, usize), ()>, _width: usize, height: usize) -> u64 {
    let mut count: u64 = 0;
    for (i, j) in map.keys() {
        for d in 1..height - i {
            if map.contains_key(&(*i, j + d))
                && map.contains_key(&(i + d, *j))
                && map.contains_key(&(i + d, j + d))
            {
                count += 1;
            }
        }
    }
    count
}

fn count_squares_with_rotations(
    map: HashMap<(usize, usize), ()>,
    width: usize,
    height: usize,
) -> u64 {
    let mut count: u64 = 0;
    for (i, j) in map.keys() {
        for h in 1..height - i {
            for w in 1..width - j {
                if map.contains_key(&(i + h, j + w))
                    && j + w >= h
                    && *j >= h
                    && map.contains_key(&(i + h + w, j + w - h))
                    && map.contains_key(&(i + w, j - h))
                {
                    count += 1;
                }
            }
        }
    }
    count
}

pub fn part1(input: &str) -> anyhow::Result<()> {
    let (map, width, height) = parse_input(&input);
    let result = count_squares(map, width, height);
    println!("Result: {result}");
    Ok(())
}

pub fn part2(input: &str) -> anyhow::Result<()> {
    let (map, width, height) = parse_input(&input);
    let result = count_squares(map.clone(), width, height)
        + count_squares_with_rotations(map, width, height);
    println!("Result: {result}");
    Ok(())
}

#[rstest]
#[case("#...#\n.....\n.....\n.....\n#...#", 1)]
#[case("#.###\n.##\n.#\n##.##\n.#.#.\n.##.#", 1)]
#[case("#..#\n.##.\n.##.\n#..#", 2)]
#[case("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
#[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
fn test_part1(#[case] input: &str, #[case] expected: u64) {
    let (map, width, height) = parse_input(&input);
    let result = count_squares(map, width, height);
    assert_eq!(result, expected)
}

#[rstest]
#[case("#...#\n.....\n.....\n.....\n#...#", 1)]
#[case(".#...\n....#\n.....\n#....\n...#.", 1)]
#[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
#[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
#[case("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..", 6)]
#[case("#######\n#######\n#######\n#######\n#######\n#######\n#######", 196)]
fn test_part2(#[case] input: &str, #[case] expected: u64) {
    let (map, width, height) = parse_input(&input);
    let result = count_squares(map.clone(), width, height)
        + count_squares_with_rotations(map, width, height);
    assert_eq!(result, expected)
}
