use aoc::prelude::*;

fn neighbors_2(maze: &HashSet<IVec2>, posns: &Vec<IVec2>) -> Vec<Vec<IVec2>> {
    let mut ret = Vec::new();
    for v in DIR_4_32 {
        let mut posns = posns.clone();
        for i in posns.iter_mut() {
            if maze.contains(&(*i + v)) {
                *i = *i + v;
            }
        }
        ret.push(posns);
    }

    ret
}

fn heuristic_2(ends: &Vec<IVec2>, posns: &Vec<IVec2>) -> i32 {
    ends.iter()
        .zip(posns.iter())
        .map(|(a, b)| (a - b).taxi_len())
        .max()
        .unwrap()
}

fn main() {
    let mut maze: HashSet<IVec2> = HashSet::default();

    // Start and goal points grouped by maze group.
    let mut starts: Vec<Vec<IVec2>> = Vec::new();
    let mut ends: Vec<Vec<IVec2>> = Vec::new();

    // Assumption: Starts and ends end up in the same order because of the
    // structure of the input. Starts show up earlier than ends.
    for (p, c) in stdin_grid_iter(&mut Default::default()) {
        let p = IVec2::from(p);
        match c {
            '.' => {}
            '@' => {
                if starts.is_empty() {
                    starts.push(vec![p]);
                    ends.push(vec![]);
                } else {
                    let idx = starts.len() - 1;
                    // Different y coordinate than before, so we create a new
                    // group.
                    if p.y != starts[idx][0].y {
                        starts.push(vec![p]);
                        ends.push(vec![]);
                    } else {
                        starts[idx].push(p)
                    }
                }
            }
            'S' => {
                // Assuming we hit the corresponding @ already before we end
                // up here so the group has been set correctly.
                let idx = ends.len() - 1;
                ends[idx].push(p);
            }
            _ => continue,
        }
        // Insert ., @, S as valid floors.
        maze.insert(p);
    }

    let neighbors = |&p: &IVec2| neighbors_4_32(p).filter(|p| maze.contains(p));

    let mut p1 = 1;
    for i in 0..starts.len() {
        p1 *= starts[i]
            .iter()
            .zip(ends[i].iter())
            .map(|(s, e)| grid_astar(s, e, &neighbors).unwrap().len() - 1)
            .sum::<usize>();
    }
    println!("{p1}");

    let mut p2 = 1;
    for (s, e) in starts.iter().zip(ends.iter()) {
        p2 *= astar_search(
            s,
            |p| neighbors_2(&maze, p),
            |p| heuristic_2(e, p),
            |p| p == e
        )
        .unwrap()
        .len()
            - 1;
    }
    println!("{p2}");
}
