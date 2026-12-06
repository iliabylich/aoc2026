use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

fn main() {
    let input = include_str!("input1.txt");
    println!(
        "{}",
        solve(
            input,
            Coordinates { x: 47, y: 30 },
            Coordinates { x: 29, y: 59 },
            Coordinates { x: 56, y: 35 },
            2026
        )
    );
}

type Graph = HashMap<u64, HashSet<u64>>;

#[derive(Debug, Clone, Copy)]
struct Coordinates {
    x: u64,
    y: u64,
}

fn solve(
    input: &str,
    id1: Coordinates,
    id2: Coordinates,
    id3: Coordinates,
    looking_for_coordinates: u64,
) -> String {
    let mut graph = Graph::new();
    for line in input.trim().lines() {
        let (from, to) = line.trim().split_once('-').unwrap();
        let from = from.parse::<u64>().unwrap();
        for to in to.split(',') {
            let to = to.parse::<u64>().unwrap();
            graph.entry(from).or_default().insert(to);
            graph.entry(to).or_default().insert(from);
        }
    }

    let (side, sides_iter) = get_sides(&graph);
    println!("side={side}");

    let mut valid_matrices = vec![];

    for (angle1, angle2) in sides_iter {
        println!("========== {angle1} {angle2}");
        let matrix = planar(&graph, angle1, angle2, side);
        println!("{matrix:?}");
        if let Some((dx, dy)) = validate(&matrix, id1, id2, id3) {
            valid_matrices.push((matrix, dx, dy));
        }
    }

    assert_eq!(valid_matrices.len(), 1);
    let (matrix, dx, dy) = valid_matrices.pop().unwrap();

    let Coordinates { x, y } = coordinates_of(&matrix, looking_for_coordinates);

    format!("{},{}", x as i64 + dx, y as i64 + dy)
}

fn find_angles(graph: &Graph) -> [u64; 4] {
    graph
        .iter()
        .filter(|(_id, connections)| connections.len() == 2)
        .map(|(id, _connections)| *id)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn find_all_distances_from(graph: &Graph, from: u64) -> HashMap<u64, u64> {
    let mut q = VecDeque::<(u64, u64)>::new();
    q.push_back((from, 0));
    let mut seen = HashMap::<u64, u64>::new();

    while let Some((node, distance)) = q.pop_front() {
        match seen.entry(node) {
            Entry::Occupied(mut occupied) => {
                if distance >= *occupied.get() {
                    continue;
                }
                occupied.insert(distance);
            }
            Entry::Vacant(vacant) => {
                vacant.insert(distance);
            }
        }
        // println!("{from} -> {node} in {distance}");

        for to in &graph[&node] {
            q.push_back((*to, distance + 1));
        }
    }

    seen
}

fn find_distance_from_to(graph: &Graph, from: u64, to: u64) -> u64 {
    *find_all_distances_from(graph, from).get(&to).unwrap()
}

fn get_sides(graph: &Graph) -> (usize, impl Iterator<Item = (u64, u64)>) {
    let angles = find_angles(graph);
    let mut distances = vec![];
    for a1 in angles {
        for a2 in angles {
            if a1 != a2 {
                distances.push((a1, a2, find_distance_from_to(graph, a1, a2) as usize));
            }
        }
    }
    distances.sort_unstable_by_key(|(a1, a2, distance)| (*distance, *a1, *a2));
    let (_, _, side) = distances[0];
    distances.retain(|(_, _, distance)| *distance == side);
    println!("{distances:?}");

    (side, distances.into_iter().map(|(a1, a2, _)| (a1, a2)))
}

fn find_shortest_route(graph: &Graph, from: u64, to: u64) -> Vec<u64> {
    struct QueueItem {
        node: u64,
        came_from: u64,
        distance: u64,
    }
    let mut q = VecDeque::<QueueItem>::new();
    q.push_back(QueueItem {
        node: from,
        came_from: from,
        distance: 0,
    });

    #[derive(Debug)]
    struct SeenItem {
        came_from: u64,
        distance: u64,
    }
    let mut seen = HashMap::<u64, SeenItem>::new();

    while let Some(QueueItem {
        node,
        came_from,
        distance,
    }) = q.pop_front()
    {
        match seen.entry(node) {
            Entry::Occupied(mut occupied) => {
                if distance >= occupied.get().distance {
                    continue;
                }
                occupied.insert(SeenItem {
                    came_from,
                    distance,
                });
            }
            Entry::Vacant(vacant) => {
                vacant.insert(SeenItem {
                    came_from,
                    distance,
                });
            }
        }
        // println!("{from} -> {node} in {distance}");

        for to in &graph[&node] {
            q.push_back(QueueItem {
                node: *to,
                came_from: node,
                distance: distance + 1,
            });
        }
    }

    let mut route = vec![to];
    while *route.last().unwrap() != from {
        let last = *route.last().unwrap();
        let SeenItem { came_from, .. } = seen.remove(&last).unwrap();
        route.push(came_from);
    }
    route.reverse();

    assert_eq!(route[0], from);
    assert_eq!(route[route.len() - 1], to);

    route
}

fn take_line(graph: &mut Graph, left: u64, right: u64) -> (Vec<u64>, Option<(u64, u64)>) {
    let route = find_shortest_route(graph, left, right);
    println!("{left} -> {right} = {route:?}");

    fn below(graph: &Graph, node: u64, exclude: &[u64]) -> Option<u64> {
        let mut iter = graph
            .get(&node)
            .unwrap()
            .iter()
            .copied()
            .filter(|node| !exclude.contains(node));
        let below = iter.next()?;
        assert_eq!(iter.next(), None);
        Some(below)
    }
    let next_left = below(graph, left, &route);
    let next_right = below(graph, right, &route);

    println!("nextl={next_left:?} nextr={next_right:?}");

    for node in route.iter() {
        let connections = graph.remove(node).unwrap();
        for other in connections {
            assert!(graph.get_mut(&other).unwrap().remove(node));
        }
    }

    (route, next_left.zip(next_right))
}

fn planar(graph: &Graph, mut angle1: u64, mut angle2: u64, side: usize) -> Vec<Vec<u64>> {
    let mut graph = graph.clone();
    let mut matrix = vec![];

    loop {
        println!("graph={graph:?}");
        println!("angle1={angle1} angle2={angle2}");
        let (line, next) = take_line(&mut graph, angle1, angle2);
        println!("{line:?}");
        assert_eq!(line.len(), side + 1);

        matrix.push(line);

        let Some((nextl, nextr)) = next else {
            break;
        };

        angle1 = nextl;
        angle2 = nextr;
    }
    assert_eq!(matrix.len(), side + 1);

    matrix
}

fn vector(from: Coordinates, to: Coordinates) -> (i64, i64) {
    (to.x as i64 - from.x as i64, to.y as i64 - from.y as i64)
}

fn coordinates_of(matrix: &[Vec<u64>], id: u64) -> Coordinates {
    for (rowno, row) in matrix.iter().enumerate() {
        for (colno, cell) in row.iter().enumerate() {
            if *cell == id {
                return Coordinates {
                    x: rowno as u64,
                    y: colno as u64,
                };
            }
        }
    }
    panic!("can't find {id}")
}

fn validate(
    matrix: &[Vec<u64>],
    id1: Coordinates,
    id2: Coordinates,
    id3: Coordinates,
) -> Option<(i64, i64)> {
    let actual_id1 = coordinates_of(matrix, 1);
    let actual_id2 = coordinates_of(matrix, 2);
    let actual_id3 = coordinates_of(matrix, 3);

    if vector(id1, id2) == vector(actual_id1, actual_id2)
        && vector(id1, id3) == vector(actual_id1, actual_id3)
        && vector(id2, id3) == vector(actual_id2, actual_id3)
    {
        Some((
            id1.x as i64 - actual_id1.x as i64,
            id1.y as i64 - actual_id1.y as i64,
        ))
    } else {
        None
    }
}

#[test]
fn test() {
    assert_eq!(
        solve(
            "
            7-8
            6-9,8
            1-4,6
            5-7,6,2
            9-2,4
            3-1
            8-3
        ",
            Coordinates { x: 11, y: 20 },
            Coordinates { x: 10, y: 22 },
            Coordinates { x: 12, y: 20 },
            7
        ),
        "12,22"
    );
}
