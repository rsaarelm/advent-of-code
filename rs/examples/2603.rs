use aoc::prelude::*;

fn has_square(points: &HashSet<IVec2>, p1: IVec2, p2: IVec2) -> bool {
    let p3 = ivec2(p1.x + (p1.y - p2.y), p1.y - (p1.x - p2.x));
    let p4 = p3 - (p1 - p2);
    points.contains(&p3) && points.contains(&p4)
}

fn main() {
    let points: HashSet<IVec2> = stdin_grid_iter(&mut Default::default())
        .filter_map(|(p, c)| (c == '#').then_some(p.into()))
        .collect();

    let mut p1 = 0;
    let mut p2 = 0;

    for &p in &points {
        // O(n^2) goes brrr
        for &q in points.iter().filter(|q| q.x < p.x && q.y <= p.y) {
            if has_square(&points, p, q) {
                if p.y == q.y {
                    p1 += 1;
                }
                p2 += 1;
            }
        }
    }

    println!("{p1}");
    println!("{p2}");
}
