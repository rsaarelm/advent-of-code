use itertools::Itertools;
use lazy_regex::regex_captures;

use aoc::prelude::*;

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct Room {
    bounds: Rect<i32>,
    recursive: Vec<char>,
    mundane: Vec<char>,
}

impl Room {
    /// Door parameters are unit directions towards which the door is.
    fn dist_m(&self, door_1: IVec2, door_2: IVec2) -> Option<usize> {
        let center = IVec2::from(self.bounds.center());

        let start = center + center * door_1;
        let end = center + center * door_2;

        grid_astar(&start, &end, |&v| self.neighbors_m(v)).map(|v| v.len())
    }

    fn neighbors_m(&self, pos: IVec2) -> Vec<IVec2> {
        neighbors_4_32(pos)
            .filter(|&p| {
                self.bounds.contains(p)
                    && self.mundane[self.bounds.idx(p)] == '.'
            })
            .collect()
    }
}

#[memoize]
fn cost(
    rooms: PtrId<HashMap<char, Room>>,
    level: usize,
    id: char,
    door_1: IVec2,
    door_2: IVec2,
) -> usize {
    // Unfounded assumption: Best paths are center-of-edge to center-of-edge
    // at every level.

    let room = rooms.get(&id).unwrap().clone();

    if level == 0 {
        return match room.dist_m(door_1, door_2) {
            Some(n) => n,
            // HACK: Return very high costs for impassable rooms, making these
            // too high causes overflows but they need to be huge for search
            // to reliably fail with giant grids.
            None => usize::MAX >> 16,
        };
    }

    let center = IVec2::from(room.bounds.center());

    let start = center + center * door_1;

    // Finishing means you step out of the last room, so add the "+ door_2"
    // step here.
    let end = center + center * door_2 + door_2;
    let path = pathfinding::prelude::astar(
        &(door_1, start),
        |(door_1, a)| {
            let rooms = rooms.clone();
            DIR_4_32
                .iter()
                .filter_map(|&door_2| {
                    let p = *a + door_2;
                    if door_2 == *door_1
                        || (p != end && !room.bounds.contains(p))
                    {
                        return None;
                    }
                    let cost = cost(
                        rooms.clone(),
                        level - 1,
                        room.recursive[room.bounds.idx(*a)],
                        *door_1,
                        door_2,
                    );
                    Some(((-door_2, p), cost))
                })
                .collect::<Vec<_>>()
        },
        |(_, a)| (*a - end).taxi_len() as usize,
        |(_, a)| *a == end,
    );
    match path {
        Some((_, cost)) => cost,
        _ => usize::MAX / 2,
    }
}

fn main() {
    let mut rooms = HashMap::default();

    for (name, rec, mun) in stdin_string().split("\n\n").map(str::trim).tuples()
    {
        let (_, name) = regex_captures!(r#"^Room "(.)":$"#, name).unwrap();

        let (bounds, recursive) = grid(rec);
        let (mun_bounds, mundane) = grid(mun);

        debug_assert_eq!(bounds, mun_bounds);

        rooms.insert(
            name.chars().next().unwrap(),
            Room {
                bounds,
                recursive,
                mundane,
            },
        );
    }

    let rooms = PtrId::new(rooms);

    // Cost function adds a final step that takes you outside the facility,
    // correct for that with the -1.
    if rooms.len() == 4 {
        // Test small traversal with the example.
        debug_assert_eq!(
            cost(rooms.clone(), 1, 'T', ivec2(-1, 0), ivec2(1, 0)) - 1,
            40
        );
    }

    println!(
        "{}",
        cost(rooms.clone(), 9, 'T', ivec2(-1, 0), ivec2(1, 0)) - 1
    );
}
