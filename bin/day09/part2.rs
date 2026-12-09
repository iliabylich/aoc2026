use itertools::Itertools;
use std::{
    assert_matches,
    collections::{HashMap, VecDeque},
};

// 1. repeat "derive_all" from part 1
// 2. find all clusters of dots as sets of locations
// 3. for each set generate a set of potential solutions that at least don't break wiring rules
// 4. filter out those those introduce non-global loops
// 5. end up with 16k permutions
// 6. run them manually, find the first that generates a full loop
// 7. repeat "microseconds_needed_to_print" from part 1
fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

fn solve(input: &str) -> u64 {
    let mut matrix = Matrix::parse(input);
    matrix.derive_all();
    // println!("{matrix}");
    matrix.repair();
    matrix.microseconds_needed_to_print()
}

#[must_use]
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Loc {
    row: usize,
    col: usize,
}

impl std::fmt::Debug for Loc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.row, self.col)
    }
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
#[derive(Debug, PartialEq, Eq, Clone)]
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
            // println!("================");
            // println!("{self}");

            let derivable = self.derivable_cells();
            if derivable.is_empty() {
                break;
            }

            for (loc, derived) in derivable {
                // println!("derived {loc:?} = {derived}");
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

        match Cell::derive_from_connections(left, right, above, below) {
            MaybeUnknown::Known(derived) => Some(MaybeUnknown::Known(derived)),
            MaybeUnknown::Unknown => Some(MaybeUnknown::Unknown),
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

    fn assert_valid_relationship(&self, loc1: Loc, dir: Direction, loc2: Loc) {
        assert!(
            loc1.row.abs_diff(loc2.row) == 1 || loc1.col.abs_diff(loc2.col) == 1,
            "{loc1:?} {loc2:?}"
        );

        let dirs1 = self.cells[loc1.row][loc1.col].directions().unwrap();
        let dirs2 = self.cells[loc2.row][loc2.col].directions().unwrap();
        assert!(dirs1.contains(&dir), "{dirs1:?} {dir:?}");
        assert!(dirs2.contains(&dir.rev()), "{dirs2:?} {:?}", dir.rev());
    }

    fn find_clusters_and_solutions(&mut self) -> Vec<Vec<HashMap<Loc, Cell>>> {
        let mut out = Vec::new();
        let clusters = Cluster::find_all(self);

        for (i, cluster1) in clusters.iter().enumerate() {
            for (j, cluster2) in clusters.iter().enumerate() {
                if i != j {
                    for item in cluster1 {
                        assert!(!cluster2.contains(item));
                    }
                    for item in cluster2 {
                        assert!(!cluster1.contains(item));
                    }
                }
            }
        }

        for cluster in clusters {
            let before = self.clone();
            let mut solutions = Cluster::fill(cluster.clone(), self);
            assert_eq!(&before, self);

            solutions.retain(|solution| {
                let cycles = Cycler::forms_inner_cycle(self.clone(), solution);
                if cycles {
                    // println!("-- {solution:?}");
                } else {
                    // println!("++ {solution:?}");
                }
                !cycles
            });

            if solutions.len() == 1 {
                let solution = solutions.into_iter().next().unwrap();
                for (loc, cell) in solution {
                    assert_eq!(self.cells[loc.row][loc.col], Cell::Damaged);
                    self.cells[loc.row][loc.col] = cell;
                }
            } else {
                out.push(solutions);
            }
        }

        let combinations = out
            .iter()
            .map(|solutions| solutions.len())
            .product::<usize>();
        println!("total number of combinations: {combinations}");

        out
    }

    fn repair(&mut self) {
        let batches_of_solutions = self.find_clusters_and_solutions();
        // println!("{}", self);

        let target = self
            .cells
            .iter()
            .map(|row| {
                row.iter()
                    .filter(|cell| !matches!(cell, Cell::Obstruction))
                    .count()
            })
            .sum::<usize>();

        if let Some(cycle) = Cycler::find_full_cycle(self, Loc { row: 0, col: 0 }, target) {
            println!("already cycled: {cycle:?}");
            return;
        }

        for solutions in batches_of_solutions.iter().multi_cartesian_product() {
            let mut matrix = self.clone();
            for solution in solutions {
                for (loc, cell) in solution.iter() {
                    assert_eq!(matrix.cells[loc.row][loc.col], Cell::Damaged);
                    matrix.cells[loc.row][loc.col] = *cell;
                }
            }
            if let Some(_cycle) = Cycler::find_full_cycle(&matrix, Loc { row: 0, col: 0 }, target) {
                *self = matrix;
                return;
            }
        }
        panic!("no solution");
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

    fn matches_strictly(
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

    fn matches_somehow(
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
            matches!(set1, Known(Present) | Unknown)
                && matches!(set2, Known(Present) | Unknown)
                && matches!(unset1, Known(Absent | DoesNotExist) | Unknown)
                && matches!(unset2, Known(Absent | DoesNotExist) | Unknown)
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

    const CASES: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::BelowRight,
        Self::BelowLeft,
        Self::AboveRight,
        Self::AboveLeft,
    ];

    fn derive_from_connections(
        left: MaybeUnknown<Connection>,
        right: MaybeUnknown<Connection>,
        above: MaybeUnknown<Connection>,
        below: MaybeUnknown<Connection>,
    ) -> MaybeUnknown<Self> {
        let mut out = None;

        for case in Self::CASES {
            if case.matches_strictly(left, right, above, below) {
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

    fn is_set(&self) -> bool {
        matches!(
            self,
            Self::Vertical
                | Self::Horizontal
                | Self::BelowRight
                | Self::BelowLeft
                | Self::AboveRight
                | Self::AboveLeft
        )
    }

    fn directions(&self) -> Option<[Direction; 2]> {
        match self {
            Self::Obstruction => None,
            Self::Damaged => None,
            Self::Vertical => Some([Direction::Above, Direction::Below]),
            Self::Horizontal => Some([Direction::Left, Direction::Right]),
            Self::BelowRight => Some([Direction::Below, Direction::Right]),
            Self::BelowLeft => Some([Direction::Below, Direction::Left]),
            Self::AboveRight => Some([Direction::Above, Direction::Right]),
            Self::AboveLeft => Some([Direction::Above, Direction::Left]),
        }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Above,
    Below,
    Left,
    Right,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Above, Self::Below, Self::Left, Self::Right];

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

//

#[derive(Debug)]
struct Cluster;

impl Cluster {
    fn find_all(matrix: &Matrix) -> Vec<Vec<Loc>> {
        let mut out = vec![];

        for row in 0..matrix.nrows {
            for col in 0..matrix.ncols {
                let loc = Loc { row, col };
                if out.iter().any(|cluster: &Vec<Loc>| cluster.contains(&loc)) {
                    continue;
                }

                if matches!(matrix.cells[row][col], Cell::Damaged) {
                    let mut visited = Self::bfs(matrix, loc).into_keys().collect::<Vec<_>>();
                    visited.sort_unstable();
                    out.push(visited);
                }
            }
        }

        out
    }

    fn bfs(matrix: &Matrix, loc: Loc) -> HashMap<Loc, usize> {
        let mut queue = VecDeque::new();
        queue.push_back((loc, 0));
        let mut visited = HashMap::<Loc, usize>::new();

        while let Some((loc, distance)) = queue.pop_front() {
            if visited.contains_key(&loc) {
                continue;
            }
            visited.insert(loc, distance);

            let neighbours = Neighbours::of(loc, matrix.nrows, matrix.ncols);

            for direction in Direction::ALL {
                let Some(next) = neighbours.get(direction) else {
                    continue;
                };

                if matches!(matrix.cells[next.row][next.col], Cell::Damaged) {
                    queue.push_back((next, distance + 1));
                }
            }
        }

        visited
    }

    fn can_set(matrix: &Matrix, loc: Loc, cell: Cell) -> bool {
        let left = matrix.derive_connection(loc, Direction::Left);
        let right = matrix.derive_connection(loc, Direction::Right);
        let above = matrix.derive_connection(loc, Direction::Above);
        let below = matrix.derive_connection(loc, Direction::Below);
        cell.matches_somehow(left, right, above, below)
    }

    fn fill(mut cluster: Vec<Loc>, matrix: &mut Matrix) -> Vec<HashMap<Loc, Cell>> {
        let mut pool = vec![];
        let mut decision = HashMap::new();
        Self::dfs(&mut cluster, matrix, &mut decision, &mut pool);
        assert!(!pool.is_empty());

        pool
    }

    fn find_best(cluster: &Vec<Loc>, matrix: &Matrix) -> (usize, Loc) {
        for (idx, loc) in cluster.iter().enumerate() {
            let Neighbours {
                left,
                right,
                above,
                below,
            } = Neighbours::of(*loc, matrix.nrows, matrix.ncols);

            let mut count = 0;
            if let Some(left) = left
                && matrix.cells[left.row][left.col].is_set()
            {
                count += 1;
            }
            if let Some(right) = right
                && matrix.cells[right.row][right.col].is_set()
            {
                count += 1;
            }
            if let Some(above) = above
                && matrix.cells[above.row][above.col].is_set()
            {
                count += 1;
            }
            if let Some(below) = below
                && matrix.cells[below.row][below.col].is_set()
            {
                count += 1;
            }

            if count >= 2 {
                return (idx, *loc);
            }
        }

        unreachable!("can't choose the best in cluster {cluster:?}")
    }

    fn dfs(
        cluster: &mut Vec<Loc>,
        matrix: &mut Matrix,
        decision: &mut HashMap<Loc, Cell>,
        pool: &mut Vec<HashMap<Loc, Cell>>,
    ) {
        if cluster.is_empty() {
            pool.push(decision.clone());
            return;
        }
        let (best_idx, best) = Self::find_best(cluster, matrix);

        for case in Cell::CASES {
            if Self::can_set(matrix, best, case) {
                matrix.cells[best.row][best.col] = case;
                decision.insert(best, case);
                let _ = cluster.remove(best_idx);

                Self::dfs(cluster, matrix, decision, pool);

                cluster.insert(best_idx, best);
                decision.remove(&best);
                matrix.cells[best.row][best.col] = Cell::Damaged;
            }
        }
    }
}

struct Cycler;

impl Cycler {
    fn forms_inner_cycle(mut matrix: Matrix, substitution: &HashMap<Loc, Cell>) -> bool {
        for (loc, cell) in substitution {
            assert_eq!(matrix.cells[loc.row][loc.col], Cell::Damaged);
            matrix.cells[loc.row][loc.col] = *cell;
        }

        let full_loop_len = matrix
            .cells
            .iter()
            .map(|row| {
                row.iter()
                    .filter(|cell| !matches!(cell, Cell::Obstruction))
                    .count()
            })
            .sum::<usize>();

        for loc in substitution.keys() {
            let mut route = vec![*loc];
            if let Some(loop_kind) =
                Self::reaches_starting_poing_dfs(&matrix, &mut route, full_loop_len)
                && loop_kind == LoopKind::Partial
            {
                return true;
            }
        }

        false
    }

    fn find_full_cycle(matrix: &Matrix, start: Loc, full_loop_len: usize) -> Option<Vec<Loc>> {
        let mut route = vec![start];
        let kind = Self::reaches_starting_poing_dfs(matrix, &mut route, full_loop_len)?;
        if kind == LoopKind::Full {
            Some(route)
        } else {
            // println!("only partial loop has been found");
            None
        }
    }

    fn reaches_starting_poing_dfs(
        matrix: &Matrix,
        route: &mut Vec<Loc>,
        full_loop_len: usize,
    ) -> Option<LoopKind> {
        if route.len() > 1 && route[0] == route[route.len() - 1] {
            if route.len() - 1 == full_loop_len {
                return Some(LoopKind::Full);
            }
            return Some(LoopKind::Partial);
        }
        let loc = route[route.len() - 1];
        let neighbours = Neighbours::of(loc, matrix.nrows, matrix.ncols);

        for direction in Direction::ALL {
            let Some(nextloc) = neighbours.get(direction) else {
                continue;
            };
            if route.len() >= 2 && route[route.len() - 2] == nextloc {
                continue;
            }

            let nextcell = matrix.cells[nextloc.row][nextloc.col];

            match nextcell {
                Cell::Obstruction => {}
                Cell::Damaged => {}

                Cell::Vertical
                | Cell::Horizontal
                | Cell::BelowRight
                | Cell::BelowLeft
                | Cell::AboveRight
                | Cell::AboveLeft => {
                    let MaybeUnknown::Known(connection) = matrix.connections_of(loc) else {
                        continue;
                    };
                    if connection.get(direction) != Some(nextloc) {
                        continue;
                    }

                    matrix.assert_valid_relationship(loc, direction, nextloc);
                    route.push(nextloc);

                    if let Some(kind) =
                        Self::reaches_starting_poing_dfs(matrix, route, full_loop_len)
                    {
                        return Some(kind);
                    }

                    route.pop();
                }
            }
        }

        None
    }
}

#[derive(PartialEq, Eq)]
enum LoopKind {
    Partial,
    Full,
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
    assert_eq!(solve(input), 2663193);
}

#[test]
fn test_repair1() {
    let input = "
    F-7#F7
    L.....
    F..JF.
    L..7..
    F.....
    L-J#LJ
    ";
    let mut matrix = Matrix::parse(input);
    matrix.repair();

    let expected = Matrix::parse(
        "
        F-7#F7
        L7|FJ|
        FJLJFJ
        L7F7L7
        FJ|L7|
        L-J#LJ
        ",
    );
    assert_eq!(matrix, expected);
}

#[test]
fn test_repair2() {
    let input = "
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
    ";
    let mut matrix = Matrix::parse(input);
    matrix.repair();

    let expected = Matrix::parse(
        "
        F7F-7F7F-7
        |||FJ||L7|
        ||||FJL-J|
        |LJLJF---J
        L--7#L---7
        F--JF-7F7|
        |F7#L7||||
        |||F7|LJLJ
        |||||L---7
        LJLJL----J
        ",
    );
    assert_eq!(matrix, expected);
}
