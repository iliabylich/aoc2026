use std::collections::{HashMap, VecDeque, hash_map::Entry};

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

fn solve(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|text| {
            let map = MultiMap::parse(text);
            map.solve()
        })
        .product()
}

#[derive(Debug)]
struct MultiMap {
    maps: Vec<Map>,
}

impl MultiMap {
    fn parse(s: &str) -> Self {
        let cells = s
            .trim()
            .lines()
            .map(|line| line.trim().bytes().map(Cell::parse).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let nrows = cells.len();
        let ncols = cells[0].len();
        for row in &cells {
            assert_eq!(row.len(), ncols);
        }

        let mut columns = vec![];
        for col in 0..ncols {
            if (0..nrows).all(|row| cells[row][col] == Cell::Crystal) {
                columns.push(col);
            }
        }
        let mut maps = vec![];
        for (&col1, &col2) in columns.iter().zip(columns.iter().skip(1)) {
            let mut slice = vec![vec![]; nrows];

            for row in 0..nrows {
                for col in col1..=col2 {
                    slice[row].push(cells[row][col]);
                }
            }

            maps.push(Map::new(nrows, col2 - col1 + 1, slice));
        }
        Self { maps }
    }

    fn solve(&self) -> usize {
        self.maps.iter().map(|map| map.solve()).sum()
    }
}

#[derive(Debug)]
struct Map {
    nrows: usize,
    ncols: usize,
    cells: Vec<Vec<Cell>>,
    robot: Loc,
    shelter: Loc,
}

impl Map {
    fn new(nrows: usize, ncols: usize, cells: Vec<Vec<Cell>>) -> Self {
        assert!(nrows > 2);
        assert_eq!(nrows, cells.len());

        assert!(ncols > 2);
        for row in 0..nrows {
            assert_eq!(cells[row].len(), ncols);
        }

        for col in 0..ncols {
            assert_eq!(cells[0][col], Cell::Crystal);
            assert_eq!(cells[nrows - 1][col], Cell::Crystal);
        }

        for row in 0..nrows {
            assert_eq!(cells[row][0], Cell::Crystal);
            assert_eq!(cells[row][ncols - 1], Cell::Crystal);
        }

        let mut robot = None;
        let mut shelter = None;
        for row in 0..nrows {
            for col in 0..ncols {
                if row == 0 || col == 0 || row == nrows - 1 || col == ncols - 1 {
                    assert_eq!(cells[row][col], Cell::Crystal);
                }

                let loc = Loc { row, col };
                match cells[row][col] {
                    Cell::Shelter => {
                        assert_eq!(shelter, None);
                        shelter = Some(loc);
                    }
                    Cell::Robot => {
                        assert_eq!(robot, None);
                        robot = Some(loc);
                    }
                    _ => {}
                }
            }
        }
        let robot = robot.unwrap();
        let shelter = shelter.unwrap();

        Self {
            nrows,
            ncols,
            cells,
            robot,
            shelter,
        }
    }

    fn solve(&self) -> usize {
        self.bfs_from_robot_to_shelter()
    }

    fn bfs_from_robot_to_shelter(&self) -> usize {
        let mut queue = VecDeque::from([(self.robot, 0)]);
        let mut visited = HashMap::new();

        while let Some((loc, distance)) = queue.pop_front() {
            match visited.entry(loc) {
                Entry::Occupied(mut occupied) => {
                    if distance < *occupied.get() {
                        occupied.insert(distance);
                    } else {
                        continue;
                    }
                }
                Entry::Vacant(vacant) => {
                    vacant.insert(distance);
                }
            }

            for neighbour in loc.neighbours(self.nrows, self.ncols) {
                if matches!(
                    self.cells[neighbour.row][neighbour.col],
                    Cell::Path | Cell::Shelter
                ) {
                    queue.push_back((neighbour, distance + 1));
                }
            }
        }

        *visited.get(&self.shelter).unwrap()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl Cell {
    fn parse(byte: u8) -> Self {
        match byte {
            b'.' => Self::Path,
            b'#' => Self::Crystal,
            b'@' => Self::Robot,
            b'S' => Self::Shelter,
            _ => unreachable!(),
        }
    }

    fn to_char(&self) -> char {
        match self {
            Self::Path => '.',
            Self::Crystal => '#',
            Self::Robot => '@',
            Self::Shelter => 'S',
        }
    }
}

impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Loc {
    row: usize,
    col: usize,
}

impl Loc {
    fn left(&self) -> Option<Self> {
        Some(Self {
            row: self.row,
            col: self.col.checked_sub(1)?,
        })
    }
    fn right(&self, ncols: usize) -> Option<Self> {
        let col = self.col.checked_add(1)?;
        if col >= ncols {
            None
        } else {
            Some(Self { row: self.row, col })
        }
    }
    fn up(&self) -> Option<Self> {
        Some(Self {
            row: self.row.checked_sub(1)?,
            col: self.col,
        })
    }
    fn down(&self, nrows: usize) -> Option<Self> {
        let row = self.row.checked_add(1)?;
        if row >= nrows {
            None
        } else {
            Some(Self { row, col: self.col })
        }
    }

    fn neighbours(&self, nrows: usize, ncols: usize) -> impl Iterator<Item = Self> {
        [self.left(), self.right(ncols), self.up(), self.down(nrows)]
            .into_iter()
            .flatten()
    }
}

#[test]
fn test() {
    assert_eq!(
        solve(
            "
    ###################
    #@#...#@....#@....#
    #.#.#.#.###.#.#####
    #...#.#.#.#.#.#...#
    #.#####.#.#.#.#.#.#
    #....S#...#S#...#S#
    ###################

    #########################
    #@..#.#@....#@..#.#@....#
    #.###.#.#####.#.#.#####.#
    #.....#.#...#.#.#.#.#...#
    #####.#.#.###.###.#.#.###
    #....S#....S#....S#....S#
    #########################

    #########################
    #@..#...#@....#.#@......#
    #.#.#.#.#.#####.#.#.#####
    #.#...#.#.#.....#.#.....#
    #.#######.#.###.#.#####.#
    #...#...#.#...#.#.#...#.#
    #.#.#.###.###.#.#.###.#.#
    #.#....S#.....#S#...#..S#
    #########################
    "
        ),
        48384
    );
}
