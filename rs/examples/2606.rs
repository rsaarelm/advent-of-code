use aoc::prelude::*;

fn main() {
    let mut nodes: HashMap<i32, HashSet<i32>> = Default::default();
    for ns in stdin_lines().map(numbers::<i32>) {
        for &a in &ns[1..] {
            nodes.entry(ns[0]).or_default().insert(a);
            nodes.entry(a).or_default().insert(ns[0]);
        }
    }

    let depth: HashMap<i32, usize> = bfs2(
        |a| nodes[a].clone(),
        nodes.iter().filter_map(|(k, v)| (v.len() < 4).then_some(k)),
    )
    .collect();

    println!("{}", depth.iter().max_by_key(|(_, n)| *n).unwrap().0);

    if !nodes.contains_key(&2026) {
        eprintln!("Example input run, P2 skipped");
        return;
    }

    // Collect distances from the three anchor points.
    // For any given candidate point, distances must match.
    let dist_1: HashMap<i32, usize> = bfs(|a| nodes[a].clone(), &1).collect();
    let dist_2: HashMap<i32, usize> = bfs(|a| nodes[a].clone(), &2).collect();
    let dist_3: HashMap<i32, usize> = bfs(|a| nodes[a].clone(), &3).collect();

    // Known coordinates.
    let mut grid = HashMap::from_iter([
        (1, i64vec2(47, 30)),
        (2, i64vec2(29, 59)),
        (3, i64vec2(56, 35)),
    ]);

    // Validate candidate points against distances from anchors.
    let is_valid = |node, pos: I64Vec2| {
        dist_1[&node] as i32 == (pos - i64vec2(47, 30)).taxi_len()
            && dist_2[&node] as i32 == (pos - i64vec2(29, 59)).taxi_len()
            && dist_3[&node] as i32 == (pos - i64vec2(56, 35)).taxi_len()
    };

    let mut edge = HashSet::default();
    for (k, v) in &grid {
        for n in &nodes[k] {
            edge.insert((*n, *v));
        }
    }

    let mut filled = HashSet::default();
    while let Some((n, orig)) = edge.pop() {
        if grid.contains_key(&n) {
            continue;
        }

        let posns = neighbors_4(orig)
            .filter(|p| is_valid(n, *p) && !filled.contains(p))
            .collect::<Vec<_>>();

        //debug_assert!(posns.len() == 1);
        if posns.len() > 1 {
            // XXX Couldn't position this certainly, skip it.
            continue;
        }

        let pos = posns[0];
        grid.insert(n, pos);
        filled.insert(pos);

        for a in &nodes[&n] {
            if !grid.contains_key(a) {
                edge.insert((*a, pos));
            }
        }
    }

    eprintln!("{} % nodes positioned", grid.len() * 100 / nodes.len());

    // XXX: If the target node isn't positioned, we could probably do a second
    // phase here where the missing nodes are placed based on their filled-in
    // neighbors.

    let p2 = grid[&2026];
    println!("{},{}", p2.x, p2.y);
}
