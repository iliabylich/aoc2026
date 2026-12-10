use fxhash::FxHashMap;
use std::collections::VecDeque;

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
            // if map.maps.len() == 12 {
            //     return 0;
            // } else {
            let answer = map.solve();
            println!("{answer}");
            answer
            // }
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
        let permutations = maps
            .iter()
            .map(|map| map.available_cells)
            .product::<usize>();
        println!("permutations: {permutations}");

        Self { maps }
    }

    fn solve(&self) -> usize {
        self.bfs()
    }

    fn bfs(&self) -> usize {
        let reachable = self
            .maps
            .iter()
            .map(|map| map.reachable())
            .collect::<Vec<_>>();
        let encode = |locs: &[Loc]| CompressedPath::encode(locs, &reachable);
        let decode = |c: CompressedPath| c.decode(&reachable);

        let robots = self.maps.iter().map(|map| map.robot).collect::<Vec<_>>();
        let shelters = self.maps.iter().map(|map| map.shelter).collect::<Vec<_>>();
        let start = encode(&robots);
        let goal = encode(&shelters);

        let mut came_from = FxHashMap::<CompressedPath, (CompressedPath, Direction)>::default();
        came_from.insert(start, (start, Direction::Left));

        let mut queue = VecDeque::<(CompressedPath, u16)>::from([(start, 0)]);

        let mut prevlen = 0;

        while let Some((current, len)) = queue.pop_front() {
            if len > prevlen {
                println!("new len: {len}");
                prevlen = len;
            }

            let robots = decode(current);
            for dir in Direction::ALL {
                let next = encode(&Snapshot::go(&robots, dir, &self.maps));

                if next == current || came_from.contains_key(&next) {
                    continue;
                }
                came_from.insert(next, (current, dir));

                if next == goal {
                    let route = {
                        let mut route = Vec::new();
                        let mut current = goal;
                        while current != start {
                            let (prev, dir) = came_from[&current];
                            route.push(dir);
                            current = prev;
                        }
                        route.reverse();
                        route
                    };
                    println!("Found {route:?}");
                    return route.len();
                }
                queue.push_back((next, len + 1));
            }

            if queue.len() % 100_000 == 0 {
                println!("queue = {} visited = {}", queue.len(), came_from.len());
            }
        }

        unreachable!("no route")
    }
}

struct Snapshot;

impl Snapshot {
    fn go(robots: &[Loc], dir: Direction, maps: &[Map]) -> Vec<Loc> {
        assert_eq!(robots.len(), maps.len());

        robots
            .iter()
            .zip(maps)
            .map(|(robot, map)| {
                let neighbour = robot.neighbour_at(dir, map.nrows, map.ncols).unwrap();
                if map.cells[neighbour.row as usize][neighbour.col as usize] == Cell::Crystal {
                    *robot
                } else {
                    neighbour
                }
            })
            .collect()
    }
}

#[derive(Debug)]
struct Map {
    nrows: usize,
    ncols: usize,
    cells: Vec<Vec<Cell>>,
    robot: Loc,
    shelter: Loc,
    available_cells: usize,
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
        let mut available_cells = 0;
        for row in 0..nrows {
            for col in 0..ncols {
                if row == 0 || col == 0 || row == nrows - 1 || col == ncols - 1 {
                    assert_eq!(cells[row][col], Cell::Crystal);
                }

                let loc = Loc {
                    row: u8::try_from(row).unwrap(),
                    col: u8::try_from(col).unwrap(),
                };
                match cells[row][col] {
                    Cell::Shelter => {
                        assert_eq!(shelter, None);
                        shelter = Some(loc);
                        available_cells += 1;
                    }
                    Cell::Robot => {
                        assert_eq!(robot, None);
                        robot = Some(loc);
                        available_cells += 1;
                    }
                    Cell::Path => {
                        available_cells += 1;
                    }
                    _ => {}
                }
            }
        }
        let robot = robot.unwrap();
        let shelter = shelter.unwrap();

        println!("available cells = {available_cells}");

        Self {
            nrows,
            ncols,
            cells,
            robot,
            shelter,
            available_cells,
        }
    }

    fn reachable(&self) -> Vec<Loc> {
        let mut out = vec![];
        for row in 0..self.nrows {
            for col in 0..self.ncols {
                if matches!(
                    self.cells[row][col],
                    Cell::Path | Cell::Robot | Cell::Shelter
                ) {
                    out.push(Loc {
                        row: u8::try_from(row).unwrap(),
                        col: u8::try_from(col).unwrap(),
                    });
                }
            }
        }
        out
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

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Loc {
    row: u8,
    col: u8,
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
        if col as usize >= ncols {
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
        if row as usize >= nrows {
            None
        } else {
            Some(Self { row, col: self.col })
        }
    }

    fn neighbour_at(&self, dir: Direction, nrows: usize, ncols: usize) -> Option<Self> {
        match dir {
            Direction::Left => self.left(),
            Direction::Right => self.right(ncols),
            Direction::Up => self.up(),
            Direction::Down => self.down(nrows),
        }
    }
}

impl std::fmt::Debug for Loc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.row, self.col)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Up, Self::Down];
}

impl std::fmt::Debug for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Left => write!(f, "L"),
            Self::Right => write!(f, "R"),
            Self::Up => write!(f, "U"),
            Self::Down => write!(f, "D"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct CompressedPath(u64);

impl CompressedPath {
    fn encode(path: &[Loc], cells: &Vec<Vec<Loc>>) -> Self {
        let mut out = 0;
        for (loc, reachable_cell_within_same_map) in path.iter().zip(cells.iter()) {
            out = out * 32
                + reachable_cell_within_same_map
                    .iter()
                    .position(|x| x == loc)
                    .unwrap() as u64
        }
        Self(out)
    }

    fn decode(&self, cells: &Vec<Vec<Loc>>) -> Vec<Loc> {
        let mut n = self.0;
        let mut locs: Vec<Loc> = cells
            .iter()
            .rev()
            .map(|c| {
                let loc = c[(n % 32) as usize];
                n /= 32;
                loc
            })
            .collect();
        locs.reverse();
        locs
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
        11424
    );
}
