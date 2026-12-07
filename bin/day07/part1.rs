use std::collections::HashMap;

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

#[derive(Debug)]
enum Unknown<'a> {
    DxDyFrom(i64, i64, &'a str),
    Between(&'a str, &'a str),
}

fn solve(input: &str) -> String {
    let mut known = HashMap::<&str, (i64, i64)>::new();
    let mut unknown = HashMap::<&str, Unknown>::new();

    for line in input.trim().lines() {
        let line = line.trim();

        let (name, rest) = line.split_once(" ").unwrap();
        let rest = rest.strip_prefix("is ").unwrap();

        if let Some(at) = rest.strip_prefix("at ") {
            let (x, y) = at.split_once(',').unwrap();
            let x = x.parse::<i64>().unwrap();
            let y = y.parse::<i64>().unwrap();
            known.insert(name, (x, y));
        } else if let Some(between) = rest.strip_prefix("between ") {
            let (name1, name2) = between.split_once(" and ").unwrap();
            unknown.insert(name, Unknown::Between(name1, name2));
        } else if let Some((dxdy, from)) = rest.split_once(" from ") {
            let (dx, dy) = dxdy.split_once(',').unwrap();
            let dx = dx.parse::<i64>().unwrap();
            let dy = dy.parse::<i64>().unwrap();
            unknown.insert(name, Unknown::DxDyFrom(dx, dy, from));
        }
    }

    loop {
        println!("======================");
        println!("{known:?}");
        println!("{unknown:?}");

        let located = locate(&known, &unknown);
        println!("{located:?}");

        // if let Some((x, y)) = located.get("SHOVEL") {
        //     return format!("{x},{y}");
        // }

        if located.is_empty() {
            break;
        }
        for (name, (x, y)) in located {
            unknown.remove(name);
            known.insert(name, (x, y));
        }
    }

    println!("{known:?}");
    panic!("can't find the shovel")
}

fn locate<'a>(
    known: &HashMap<&'a str, (i64, i64)>,
    unknown: &HashMap<&'a str, Unknown>,
) -> HashMap<&'a str, (i64, i64)> {
    let mut out = HashMap::new();

    for (name, kind) in unknown {
        match kind {
            Unknown::DxDyFrom(dx, dy, from) => {
                let Some((x, y)) = known.get(from) else {
                    continue;
                };
                out.insert(*name, (x + dx, y + dy));
            }
            Unknown::Between(a, b) => {
                let Some((ax, ay)) = known.get(a) else {
                    continue;
                };
                let Some((bx, by)) = known.get(b) else {
                    continue;
                };
                assert_eq!((ax + bx) % 2, 0);
                assert_eq!((ay + by) % 2, 0);
                out.insert(*name, ((ax + bx) / 2, (ay + by) / 2));
            }
        }
    }

    out
}

#[test]
fn test() {
    assert_eq!(
        solve(
            "
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        "
        ),
        "10185,13797"
    );
}
