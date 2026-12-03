use std::collections::{HashMap, HashSet};

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

#[derive(PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
struct Point {
    row: usize,
    col: usize,
}

impl core::fmt::Debug for Point {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(row={},col={})", self.row, self.col)
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
struct Case {
    points: [Point; 4],
    nrows: usize,
    ncols: usize,
}

impl Case {
    fn new(mut points: [Point; 4], nrows: usize, ncols: usize) -> Self {
        points.sort_unstable();
        Self {
            points,
            nrows,
            ncols,
        }
    }
}

impl core::fmt::Debug for Case {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "-------------------------")?;
        for row in 0..self.nrows {
            for col in 0..self.ncols {
                let c = if self.points.contains(&Point { row, col }) {
                    '#'
                } else {
                    '.'
                };
                write!(f, "{c}")?;
            }
            writeln!(f)?;
        }
        write!(f, "-------------------------")?;
        Ok(())
    }
}

fn solve(input: &str) -> u64 {
    let input = input.trim();

    let mut row_to_cols = HashMap::<usize, Vec<usize>>::new();
    let mut col_to_rows = HashMap::<usize, Vec<usize>>::new();
    let mut all = HashSet::<Point>::new();
    let nrows = input.lines().count();
    let ncols = input.lines().next().unwrap().trim().chars().count();

    for (row, line) in input.lines().enumerate() {
        for (col, c) in line.trim().chars().enumerate() {
            match c {
                '.' => continue,
                '#' => {}
                _ => panic!("unknown {c:?}"),
            }

            row_to_cols.entry(row).or_default().push(col);
            col_to_rows.entry(col).or_default().push(row);
            all.insert(Point { row, col });
        }
    }

    println!("rows={nrows} cols={ncols} count={}", all.len());
    let mut cases = HashSet::<Case>::new();

    for top_left in all.iter().copied() {
        for top_right in all.iter().copied() {
            if top_left == top_right {
                continue;
            }

            let Some((_rotations, bottom_left, bottom_right)) =
                rotate_left_and_restore(top_left, top_right)
            else {
                continue;
            };

            if all.contains(&bottom_left) && all.contains(&bottom_right) {
                let case = Case::new(
                    [top_left, top_right, bottom_left, bottom_right],
                    nrows,
                    ncols,
                );

                cases.insert(case);
            }
        }
    }

    // for case in cases.iter() {
    //     println!("{case:?}");
    // }

    cases.len() as u64
}

fn rotate_left_and_restore(top_left: Point, top_right: Point) -> Option<(usize, Point, Point)> {
    assert_ne!(top_left, top_right);

    // .#...
    // ....#
    // .....
    // #....
    // ...#.
    let rotation = top_right.row.checked_sub(top_left.row)?;

    let top_before_rotation = top_left.row;
    let right_before_rotation = top_right.col;
    let left_before_rotation = top_left.col.checked_sub(rotation)?;
    let side = right_before_rotation.checked_sub(left_before_rotation)?;
    if side == 0 {
        return None;
    }
    let bottom_before_rotation = top_before_rotation + side;

    let bottom_left = Point {
        row: bottom_before_rotation.checked_sub(rotation)?,
        col: left_before_rotation,
    };

    let bottom_right = Point {
        row: bottom_before_rotation,
        col: right_before_rotation.checked_sub(rotation)?,
    };

    let row_bounds = top_before_rotation..=bottom_before_rotation;
    assert!(row_bounds.end() >= row_bounds.start(), "{row_bounds:?}");

    let col_bounds = left_before_rotation..=right_before_rotation;
    assert!(col_bounds.end() >= col_bounds.start(), "{col_bounds:?}");

    for point in [top_left, top_right, bottom_left, bottom_right] {
        let inside = row_bounds.contains(&point.row) && col_bounds.contains(&point.col);
        if !inside {
            return None;
        }
    }

    Some((rotation, bottom_left, bottom_right))
}

#[test]
fn test_rotate_left_and_restore() {
    let top_left = Point { row: 0, col: 1 };
    let top_right = Point { row: 1, col: 4 };
    let bottom_left = Point { row: 3, col: 0 };
    let bottom_right = Point { row: 4, col: 3 };

    assert_eq!(
        rotate_left_and_restore(top_left, top_right),
        Some((1, bottom_left, bottom_right))
    );
    assert_eq!(rotate_left_and_restore(top_left, bottom_left), None);
    assert_eq!(rotate_left_and_restore(top_left, bottom_right), None);

    assert_eq!(rotate_left_and_restore(top_right, top_left), None);
    assert_eq!(rotate_left_and_restore(top_right, bottom_left), None);
    assert_eq!(rotate_left_and_restore(top_right, bottom_right), None);

    assert_eq!(rotate_left_and_restore(bottom_left, top_left), None);
    assert_eq!(rotate_left_and_restore(bottom_left, top_right), None);
    assert_eq!(rotate_left_and_restore(bottom_left, bottom_right), None);

    assert_eq!(rotate_left_and_restore(bottom_right, top_left), None);
    assert_eq!(rotate_left_and_restore(bottom_right, top_right), None);
    assert_eq!(rotate_left_and_restore(bottom_right, bottom_left), None);
}

#[test]
fn test0() {
    assert_eq!(
        solve(
            "
            .#...
            ....#
            .....
            #....
            ...#.
            "
        ),
        1
    );

    assert_eq!(
        solve(
            "
            ...#.
            #....
            .....
            ....#
            .#...
            "
        ),
        1
    );

    assert_eq!(
        solve(
            "
            ..#..
            .....
            #...#
            .....
            ..#..
            "
        ),
        1
    );
}

#[test]
fn test1() {
    assert_eq!(
        solve(
            "
            #..#..#
            .......
            .......
            #..#..#
            .......
            .......
            #..#..#
            "
        ),
        6
    );

    assert_eq!(
        solve(
            "
            ..#....
            ....#..
            .#....#
            ...#...
            #....#.
            ..#....
            ....#..
            "
        ),
        6
    );
}

#[test]
fn test2() {
    assert_eq!(
        solve(
            "
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            "
        ),
        5
    );
}

#[test]
fn test3() {
    assert_eq!(
        solve(
            "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
            "
        ),
        196
    );
}
