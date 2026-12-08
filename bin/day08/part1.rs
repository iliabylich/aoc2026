fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

fn solve(input: &str) -> String {
    let [seed, pstart, plen] = input
        .trim()
        .lines()
        .map(|line| line.trim())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let seed = seed.strip_prefix("Seed: ").unwrap();
    let pstart = pstart
        .strip_prefix("Password start: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let plen = plen
        .strip_prefix("Password length: ")
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut buf = vec![];
    buf.extend_from_slice(seed.as_bytes());

    for n in 1usize.. {
        // println!("buf = {:?}, n = {n}", std::str::from_utf8(&buf).unwrap());
        if buf.len() >= pstart + plen {
            break;
        }

        let start = n - 1;
        let end = start + n;
        let mut copy = buf[start..end].to_vec();
        copy.reverse();

        buf.extend_from_slice(&copy);
    }

    let start = pstart - 1;
    let end = start + plen;
    std::str::from_utf8(&buf[start..end]).unwrap().to_string()
}

#[test]
fn test1() {
    assert_eq!(
        solve(
            "
            Seed: abcde
            Password start: 60
            Password length: 8
            "
        ),
        "dceacbed"
    )
}

#[test]
fn test_long1() {
    assert_eq!(
        solve(
            "
            Seed: abcde
            Password start: 1000
            Password length: 8
            "
        ),
        "bccaedeb"
    )
}

#[test]
fn test_long2() {
    assert_eq!(
        solve(
            "
            Seed: abcdefg
            Password start: 1000
            Password length: 8
            "
        ),
        "bcdcgfed"
    )
}
