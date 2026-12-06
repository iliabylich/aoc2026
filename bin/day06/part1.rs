use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input));
}

type Graph = HashMap<u64, HashSet<u64>>;

fn solve(input: &str) -> u64 {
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
    println!("{graph:?}");

    let angles = find_angles(&graph);
    println!("angles: {angles:?}");

    let equally_distanced_from_angles =
        intersect4(angles.map(|angle| find_all_distances_from(&graph, angle)));

    println!("{equally_distanced_from_angles:?}");

    assert_eq!(equally_distanced_from_angles.len(), 1);

    let (node, _distance) = equally_distanced_from_angles.into_iter().next().unwrap();
    node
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

fn find_all_distances_from(graph: &Graph, from: u64) -> HashSet<(u64, u64)> {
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

    seen.into_iter().collect()
}

fn intersect4([a, b, c, d]: [HashSet<(u64, u64)>; 4]) -> HashSet<(u64, u64)> {
    let intersect2 = |a: HashSet<(u64, u64)>, b: HashSet<(u64, u64)>| -> HashSet<(u64, u64)> {
        a.intersection(&b).copied().collect()
    };
    intersect2(intersect2(a, b), intersect2(c, d))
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
        "
        ),
        6
    );
}
