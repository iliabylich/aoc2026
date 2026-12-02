use std::collections::{HashMap, hash_map::Entry};

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
enum Waypoint {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
}

impl Waypoint {
    fn new(byte: u8) -> Self {
        match byte {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,

            _ => panic!("unknown {byte}"),
        }
    }

    fn index(self) -> u8 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }

    fn distance(self, to: Self) -> u8 {
        let from = self.index();
        let mut to = to.index();
        if from >= to {
            to += 6;
        }
        to.checked_sub(from).unwrap()
    }
}

#[derive(Debug)]
struct Program {
    waypoint_to_count: HashMap<Waypoint, u64>,
}

impl Program {
    fn new() -> Self {
        Self {
            waypoint_to_count: HashMap::new(),
        }
    }

    fn add(&mut self, waypoint: Waypoint) {
        *self.waypoint_to_count.entry(waypoint).or_default() += 1;
    }

    fn next(&mut self, pos: Waypoint) -> Option<Waypoint> {
        let furthest = self
            .waypoint_to_count
            .keys()
            .max_by_key(|candidate| pos.distance(**candidate))
            .copied()?;

        match self.waypoint_to_count.entry(furthest) {
            Entry::Occupied(mut occupied) => {
                let count = occupied.get_mut();
                *count -= 1;
                if *count == 0 {
                    occupied.remove();
                }
            }
            Entry::Vacant(_) => unreachable!("bug"),
        }

        Some(furthest)
    }
}

fn solve(input: &str) -> u64 {
    let mut program = Program::new();
    for byte in input.trim().bytes() {
        let waypoint = Waypoint::new(byte);
        program.add(waypoint);
    }
    // println!("{program:?}");

    let mut pos = Waypoint::Red;
    let mut distance = 0u64;

    while let Some(next) = program.next(pos) {
        // println!("{pos:?} -> {next:?} = {}", pos.distance(next));
        distance += pos.distance(next) as u64;
        pos = next;
    }

    distance
}

#[test]
fn test() {
    assert_eq!(solve("rybryb"), 32);
    assert_eq!(solve("vrvbvg"), 33);
    assert_eq!(solve("groovyyoyo"), 55);
    assert_eq!(solve("roygbvroygbvroygbv"), 103);
}
