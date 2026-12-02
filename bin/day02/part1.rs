fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input))
}

#[derive(Debug, Clone, Copy)]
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

fn solve(input: &str) -> u64 {
    let input = input.trim().bytes().map(Waypoint::new).collect::<Vec<_>>();

    let mut pos = Waypoint::Red;
    let mut distance = 0u64;

    for target in input {
        // println!("{pos:?} -> {target:?} = {}", pos.distance(target));
        distance += pos.distance(target) as u64;
        pos = target;
    }
    distance
}

#[test]
fn test() {
    assert_eq!(solve("obbvb"), 16);
    assert_eq!(solve("roygbv"), 11);
    assert_eq!(solve("vbgyor"), 30);
    assert_eq!(solve("vvvvvv"), 35);
}
