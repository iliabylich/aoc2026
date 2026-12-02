use std::collections::HashMap;

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

fn solve(input: &str) -> u64 {
    let mut freq: HashMap<u64, i64> = HashMap::new();

    for line in input.lines() {
        let n = line.parse::<u64>().unwrap();
        *freq.entry(n).or_default() += 1;
    }

    let mut freq = freq.into_iter().collect::<Vec<_>>();
    freq.sort_unstable_by_key(|(_, count)| -*count);

    let [(a, _freqa), (b, _freqb), (c, _freqc)] = &freq[..3].try_into().unwrap();

    // println!("{a} {b} {c}");

    a * b * c
}

#[test]
fn test11() {
    let input = include_str!("test1.txt");
    assert_eq!(solve(input), 186276);
}
