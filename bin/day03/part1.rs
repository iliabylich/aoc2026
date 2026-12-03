use std::collections::{HashMap, HashSet};

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

fn solve(input: &str) -> u64 {
    let mut row_to_cols = HashMap::<usize, Vec<usize>>::new();
    let mut col_to_rows = HashMap::<usize, Vec<usize>>::new();
    let mut all = HashSet::<(usize, usize)>::new();

    for (row, line) in input.trim().lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            match c {
                '.' => continue,
                '#' => {}
                _ => panic!("unknown {c}"),
            }

            row_to_cols.entry(row).or_default().push(col);
            col_to_rows.entry(col).or_default().push(row);
            all.insert((row, col));
        }
    }

    // println!("{row_to_cols:?}");
    // println!("{col_to_rows:?}");

    let mut total = 0;

    for (top, left) in all.iter().copied() {
        let rights = row_to_cols
            .get(&top)
            .unwrap()
            .iter()
            .filter(|col| **col > left)
            .copied();

        for right in rights {
            let bottoms = col_to_rows
                .get(&left)
                .unwrap()
                .iter()
                .filter(|row| **row > top)
                .copied();

            for bottom in bottoms {
                let bottom_right = (bottom, right);
                if !all.contains(&bottom_right) {
                    continue;
                }
                let w = right.checked_sub(left).unwrap();
                assert!(w > 0);
                let h = bottom.checked_sub(top).unwrap();
                assert!(h > 0);
                if w != h {
                    continue;
                }
                // println!("[{top}-{bottom}][{left}-{right}]");
                total += 1;
            }
        }
    }

    total
}

#[test]
fn test1() {
    assert_eq!(
        solve(
            "#.#.#
.....
#.#.#
.....
#.#.#"
        ),
        5
    );
}

#[test]
fn test2() {
    assert_eq!(
        solve(
            "#####
#####
#####
#####
#####"
        ),
        30
    );
}
