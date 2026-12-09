use std::assert_matches;

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

fn solve(input: &str) -> u64 {
    let mut matrix = Matrix::parse(input);
    matrix.derive_all();
    matrix.microseconds_needed_to_print()
}

#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Loc {
    row: usize,
    col: usize,
}

impl Loc {
    fn left(self) -> Option<Self> {
        let row = self.row;
        let col = self.col.checked_sub(1)?;
        Some(Self { row, col })
    }
    fn right(self, ncols: usize) -> Option<Self> {
        let row = self.row;
        let col = self.col.checked_add(1)?;
        if col >= ncols {
            None
        } else {
            Some(Self { row, col })
        }
    }

    fn above(self) -> Option<Self> {
        let row = self.row.checked_sub(1)?;
        let col = self.col;
        Some(Self { row, col })
    }
    fn below(self, nrows: usize) -> Option<Self> {
        let row = self.row.checked_add(1)?;
        let col = self.col;
        if row >= nrows {
            None
        } else {
            Some(Self { row, col })
        }
    }
}

#[must_use]
#[derive(Debug, Clone, Copy)]
struct Neighbours {
    left: Option<Loc>,
    right: Option<Loc>,
    above: Option<Loc>,
    below: Option<Loc>,
}

impl Neighbours {
    fn of(loc: Loc, nrows: usize, ncols: usize) -> Self {
        Self {
            left: loc.left(),
            right: loc.right(ncols),
            above: loc.above(),
            below: loc.below(nrows),
        }
    }

    fn get(self, direction: Direction) -> Option<Loc> {
        match direction {
            Direction::Above => self.above,
            Direction::Below => self.below,
            Direction::Left => self.left,
            Direction::Right => self.right,
        }
    }
}

#[must_use]
#[derive(Debug, PartialEq, Eq)]
struct Matrix {
    nrows: usize,
    ncols: usize,
    cells: Vec<Vec<Cell>>,
}

impl Matrix {
    fn parse(input: &str) -> Self {
        let cells: Vec<Vec<Cell>> = input
            .trim()
            .lines()
            .map(|line| line.trim().bytes().map(Cell::parse).collect())
            .collect();

        let nrows = cells.len();
        let ncols = cells[0].len();

        for row in &cells {
            assert_eq!(row.len(), ncols, "not a rectangle");
        }
        Self {
            nrows,
            ncols,
            cells,
        }
    }

    fn derive_all(&mut self) {
        loop {
            println!("================");
            println!("{self}");

            let derivable = self.derivable_cells();
            if derivable.is_empty() {
                break;
            }

            for (loc, derived) in derivable {
                println!("derived {loc:?} = {derived}");
                self.cells[loc.row][loc.col] = derived;
            }
        }
    }

    fn connections_of(&self, loc: Loc) -> MaybeUnknown<Connections> {
        let mut out = Connections::default();

        match self.cells[loc.row][loc.col] {
            Cell::Obstruction => {}
            Cell::Damaged => return MaybeUnknown::Unknown,
            Cell::Vertical => {
                out.above = loc.above();
                out.below = loc.below(self.nrows);
            }
            Cell::Horizontal => {
                out.left = loc.left();
                out.right = loc.right(self.ncols);
            }
            Cell::BelowRight => {
                out.below = loc.below(self.nrows);
                out.right = loc.right(self.ncols);
            }
            Cell::BelowLeft => {
                out.below = loc.below(self.nrows);
                out.left = loc.left();
            }
            Cell::AboveRight => {
                out.above = loc.above();
                out.right = loc.right(self.ncols);
            }
            Cell::AboveLeft => {
                out.above = loc.above();
                out.left = loc.left();
            }
        }

        MaybeUnknown::Known(out)
    }

    fn directed_connection_of(&self, loc: Loc, direction: Direction) -> MaybeUnknown<Option<Loc>> {
        let MaybeUnknown::Known(connections) = self.connections_of(loc) else {
            return MaybeUnknown::Unknown;
        };
        MaybeUnknown::Known(connections.get(direction))
    }

    fn derive_connection(&self, from: Loc, direction: Direction) -> MaybeUnknown<Connection> {
        let neighbours = Neighbours::of(from, self.nrows, self.ncols);
        let Some(neighbour) = neighbours.get(direction) else {
            return MaybeUnknown::Known(Connection::DoesNotExist);
        };

        match self.directed_connection_of(neighbour, direction.rev()) {
            MaybeUnknown::Unknown => MaybeUnknown::Unknown,
            MaybeUnknown::Known(Some(same)) => {
                assert_eq!(from, same);
                MaybeUnknown::Known(Connection::Present)
            }
            MaybeUnknown::Known(None) => MaybeUnknown::Known(Connection::Absent),
        }
    }

    fn derive_cell(&self, loc: Loc) -> Option<MaybeUnknown<Cell>> {
        let cell = self.cells[loc.row][loc.col];

        if !matches!(cell, Cell::Damaged) {
            return None;
        }

        let left = self.derive_connection(loc, Direction::Left);
        let right = self.derive_connection(loc, Direction::Right);
        let above = self.derive_connection(loc, Direction::Above);
        let below = self.derive_connection(loc, Direction::Below);

        println!("{loc:?} {cell} has connections {left:?} {right:?} {above:?} {below:?}");

        match Cell::derive_from_connections(left, right, above, below) {
            MaybeUnknown::Known(derived) => {
                println!("[DERIVE] {derived:?}");
                Some(MaybeUnknown::Known(derived))
            }
            MaybeUnknown::Unknown => {
                println!("[DERIVE] failed");
                Some(MaybeUnknown::Unknown)
            }
        }
    }

    fn derivable_cells(&self) -> Vec<(Loc, Cell)> {
        let mut out = vec![];
        for row in 0..self.nrows {
            for col in 0..self.ncols {
                let loc = Loc { row, col };
                if let Some(MaybeUnknown::Known(derived)) = self.derive_cell(loc) {
                    out.push((loc, derived));
                }
            }
        }
        out
    }

    fn microseconds_needed_to_print(&self) -> u64 {
        let mut sum = 0;
        for row in 0..self.nrows {
            for col in 0..self.ncols {
                let cell = self.cells[row][col];
                if let Some(time) = cell.microseconds_needed_to_print(row, col) {
                    sum += time;
                }
            }
        }
        sum
    }
}

impl std::fmt::Display for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.cells {
            for cell in row {
                write!(f, "{cell}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Cell {
    fn parse(byte: u8) -> Self {
        match byte {
            b'#' => Self::Obstruction,
            b'.' => Self::Damaged,
            b'|' => Self::Vertical,
            b'-' => Self::Horizontal,
            b'F' => Self::BelowRight,
            b'7' => Self::BelowLeft,
            b'L' => Self::AboveRight,
            b'J' => Self::AboveLeft,
            _ => panic!("unknown byte {}", byte as char),
        }
    }

    fn matches_configuration(
        self,
        left: MaybeUnknown<Connection>,
        right: MaybeUnknown<Connection>,
        above: MaybeUnknown<Connection>,
        below: MaybeUnknown<Connection>,
    ) -> bool {
        use Cell::*;
        use Connection::*;
        use MaybeUnknown::*;

        fn check(
            (set1, set2): (MaybeUnknown<Connection>, MaybeUnknown<Connection>),
            (unset1, unset2): (MaybeUnknown<Connection>, MaybeUnknown<Connection>),
        ) -> bool {
            if matches!(set1, Known(Present)) && matches!(set2, Known(Present)) {
                assert_matches!(unset1, Unknown | Known(Absent) | Known(DoesNotExist));
                assert_matches!(unset2, Unknown | Known(Absent) | Known(DoesNotExist));
                return true;
            }
            if matches!(unset1, Known(Absent | DoesNotExist))
                && matches!(unset2, Known(Absent | DoesNotExist))
            {
                assert_matches!(set1, Unknown | Known(Present));
                assert_matches!(set2, Unknown | Known(Present));
                return true;
            }
            false
        }

        match self {
            Obstruction => unreachable!(),
            Damaged => unreachable!(),
            Vertical => check((above, below), (left, right)),
            Horizontal => check((left, right), (above, below)),
            BelowRight => check((below, right), (above, left)),
            BelowLeft => check((below, left), (above, right)),
            AboveRight => check((above, right), (below, left)),
            AboveLeft => check((above, left), (below, right)),
        }
    }

    fn derive_from_connections(
        left: MaybeUnknown<Connection>,
        right: MaybeUnknown<Connection>,
        above: MaybeUnknown<Connection>,
        below: MaybeUnknown<Connection>,
    ) -> MaybeUnknown<Self> {
        let mut out = None;

        for case in [
            Self::Vertical,
            Self::Horizontal,
            Self::BelowRight,
            Self::BelowLeft,
            Self::AboveRight,
            Self::AboveLeft,
        ] {
            if case.matches_configuration(left, right, above, below) {
                assert_matches!(out, None);
                out = Some(case);
            }
        }

        match out {
            Some(case) => MaybeUnknown::Known(case),
            None => MaybeUnknown::Unknown,
        }
    }

    fn microseconds_needed_to_print(&self, row: usize, col: usize) -> Option<u64> {
        let score = match self {
            Cell::Obstruction => return None,
            Cell::Damaged => return None,
            Cell::Vertical => 2,
            Cell::Horizontal => 3,
            Cell::BelowRight => 5,
            Cell::BelowLeft => 7,
            Cell::AboveRight => 11,
            Cell::AboveLeft => 13,
        };

        let factor = 1 + (row as u64) + (col as u64) * 1000;

        Some(score * factor)
    }
}

impl From<Cell> for u8 {
    fn from(cell: Cell) -> Self {
        match cell {
            Cell::Obstruction => b'#',
            Cell::Damaged => b'.',
            Cell::Vertical => b'|',
            Cell::Horizontal => b'-',
            Cell::BelowRight => b'F',
            Cell::BelowLeft => b'7',
            Cell::AboveRight => b'L',
            Cell::AboveLeft => b'J',
        }
    }
}

impl core::fmt::Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", u8::from(*self) as char)
    }
}

#[must_use]
#[derive(Debug, Clone, Copy, Default)]
struct Connections {
    left: Option<Loc>,
    right: Option<Loc>,
    above: Option<Loc>,
    below: Option<Loc>,
}

impl Connections {
    fn get(self, direction: Direction) -> Option<Loc> {
        match direction {
            Direction::Above => self.above,
            Direction::Below => self.below,
            Direction::Left => self.left,
            Direction::Right => self.right,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Direction {
    Above,
    Below,
    Left,
    Right,
}

impl Direction {
    fn rev(self) -> Self {
        match self {
            Self::Above => Self::Below,
            Self::Below => Self::Above,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Connection {
    DoesNotExist,
    Present,
    Absent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MaybeUnknown<T> {
    Known(T),
    Unknown,
}

#[test]
fn test_parse_matrix() {
    let input = "
    F-7
    |#|
    L-J
    ...
    ";
    let matrix = Matrix::parse(input);
    assert_eq!(matrix.nrows, 4);
    assert_eq!(matrix.ncols, 3);

    use Cell::*;
    assert_eq!(
        matrix.cells,
        vec![
            vec![BelowRight, Horizontal, BelowLeft],
            vec![Vertical, Obstruction, Vertical],
            vec![AboveRight, Horizontal, AboveLeft],
            vec![Damaged, Damaged, Damaged]
        ]
    )
}

#[test]
fn test_small() {
    let input = "
    ...#..
    ......
    F...F.
    L..7..
    ......
    ...#..
    ";
    let mut matrix = Matrix::parse(input);
    matrix.derive_all();

    let expected = Matrix::parse(
        "
        F-7#F7
        L.....
        F..JF.
        L..7..
        F.....
        L-J#LJ
    ",
    );
    assert_eq!(matrix, expected);
}

#[test]
fn test_large() {
    let input = "
    ..........
    .|.F..|...
    ..|....-..
    ...L.F-..J
    L...#...-.
    .....-...|
    ..7#L..|..
    |.........
    ..||..-.-.
    ..........
    ";
    let mut matrix = Matrix::parse(input);
    matrix.derive_all();

    let expected = Matrix::parse(
        "
        F7F-.....7
        |||F..|L..
        ..||FJL-..
        ...LJF-..J
        L..7#L..-7
        F..JF-.F7|
        |F7#L..|||
        |||F...JLJ
        ||||..---7
        LJLJL----J
    ",
    );
    assert_eq!(matrix, expected);
}

#[test]
fn test_score1() {
    let input = "
    F-7
    |#|
    L-J
    ";
    let matrix = Matrix::parse(input);
    assert_eq!(matrix.microseconds_needed_to_print(), 50104);
}

#[test]
fn test_score2() {
    let input = "
    ..........
    .|.F..|...
    ..|....-..
    ...L.F-..J
    L...#...-.
    .....-...|
    ..7#L..|..
    |.........
    ..||..-.-.
    ..........
    ";
    assert_eq!(solve(input), 1853455);
}
