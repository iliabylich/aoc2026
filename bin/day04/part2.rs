fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,

    Any,
}

impl Color {
    fn new(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Any,

            other => panic!("unknown char {other:?}"),
        }
    }
}

impl std::fmt::Debug for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Green => 'g',
            Self::Blue => 'b',
            Self::Violet => 'v',
            Self::Any => '?',
        };
        write!(f, "{c}")
    }
}

#[derive(Clone, Copy)]
struct SingleColorPattern(u8);

impl SingleColorPattern {
    const RED: u8 = 1 << 0;
    const ORANGE: u8 = 1 << 1;
    const YELLOW: u8 = 1 << 2;
    const GREEN: u8 = 1 << 3;
    const BLUE: u8 = 1 << 4;
    const VIOLET: u8 = 1 << 5;

    const ANY: u8 =
        Self::RED | Self::ORANGE | Self::YELLOW | Self::GREEN | Self::BLUE | Self::VIOLET;

    fn new(color: Color) -> Self {
        match color {
            Color::Red => Self(Self::RED),
            Color::Orange => Self(Self::ORANGE),
            Color::Yellow => Self(Self::YELLOW),
            Color::Green => Self(Self::GREEN),
            Color::Blue => Self(Self::BLUE),
            Color::Violet => Self(Self::VIOLET),
            Color::Any => Self(Self::ANY),
        }
    }

    fn includes_bits(&self, bits: u8) -> bool {
        self.0 & bits == bits
    }

    fn includes_specific_color(&self, color: Color) -> bool {
        match color {
            Color::Red => self.includes_bits(Self::RED),
            Color::Orange => self.includes_bits(Self::ORANGE),
            Color::Yellow => self.includes_bits(Self::YELLOW),
            Color::Green => self.includes_bits(Self::GREEN),
            Color::Blue => self.includes_bits(Self::BLUE),
            Color::Violet => self.includes_bits(Self::VIOLET),
            Color::Any => panic!("any is not a specific color"),
        }
    }

    fn colors(&self) -> impl Iterator<Item = Color> {
        macro_rules! iter {
            ($color:expr) => {
                if self.includes_specific_color($color) {
                    &[$color] as &[Color]
                } else {
                    &[]
                }
                .iter()
                .copied()
            };
        }

        core::iter::empty()
            .chain(iter!(Color::Red))
            .chain(iter!(Color::Orange))
            .chain(iter!(Color::Yellow))
            .chain(iter!(Color::Green))
            .chain(iter!(Color::Blue))
            .chain(iter!(Color::Violet))
    }

    fn do_match(&self, color: Color) -> Option<SingleColorPattern> {
        match color {
            Color::Red
            | Color::Orange
            | Color::Yellow
            | Color::Green
            | Color::Blue
            | Color::Violet => {
                if self.includes_specific_color(color) {
                    Some(Self::new(color))
                } else {
                    None
                }
            }

            Color::Any => Some(*self),
        }
    }
}

impl std::fmt::Debug for SingleColorPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut written = false;
        for color in self.colors() {
            if written {
                write!(f, "|")?;
            }
            write!(f, "{:?}", color)?;
            written = true;
        }
        Ok(())
    }
}

struct MultiColorPattern(Vec<SingleColorPattern>);

impl MultiColorPattern {
    fn new(colors: &[Color]) -> Self {
        assert!(!colors.is_empty());

        Self(
            colors
                .iter()
                .copied()
                .map(SingleColorPattern::new)
                .collect(),
        )
    }

    fn do_match(&self, colors: &[Color]) -> Option<MultiColorPattern> {
        assert!(!colors.is_empty());
        assert!(colors.len() <= self.0.len());

        let intersection = self
            .0
            .iter()
            .zip(colors)
            .map(|(&pattern, &color)| pattern.do_match(color))
            .collect::<Option<Vec<_>>>()?;

        Some(Self(intersection))
    }
}

impl std::fmt::Debug for MultiColorPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

fn solve(input: &str) -> u64 {
    let mut colors = vec![];

    for line in input.trim().lines() {
        for color in line.trim().chars().map(Color::new) {
            colors.push(color);
        }
    }
    // println!("{colors:?}");
    solve1(&colors)
}

fn solve1(colors: &[Color]) -> u64 {
    for len in 1..=colors.len() {
        let pattern = MultiColorPattern::new(&colors[0..len]);
        // println!("  testing {len}, pattern = {pattern:?}");

        let mut running_pattern = Some(pattern);
        let mut chunks = colors.chunks(len);

        while let Some(pattern) = &running_pattern
            && let Some(chunk) = chunks.next()
        {
            let left = pattern.do_match(chunk);
            // println!("    {pattern:?} + {chunk:?} -> {left:?}");

            running_pattern = left;
        }

        if let Some(pattern) = running_pattern {
            println!("  {len} fits with pattern {pattern:?}");
            return len as u64;
        }
    }

    panic!("impossible colors combination (?): {colors:?}")
}

#[test]
fn test() {
    assert_eq!(
        solve(
            "
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r
            "
        ),
        16
    );
}
