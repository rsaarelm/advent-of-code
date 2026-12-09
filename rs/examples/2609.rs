use bitvec::prelude::*;

use aoc::prelude::*;

#[derive(Clone, Default, Eq, PartialEq, Hash, Debug)]
struct Board {
    block: BitVec,
    wire: BitVec,
    bounds2: Rect<i32>,
    empty_points: i32,
}

impl Board {
    pub fn new(size: IVec2) -> Self {
        // Handle connections without extra machinery by blowing up the
        // coordinates by 2. Add a rim of 1 cell so that neighbors of all
        // points fit in the grid.
        let bounds2 = Rect::sized(size * 2 + ivec2(1, 1));
        let empty_points = size.x * size.y;

        let block = bitvec![0; bounds2.volume() as usize];
        let wire = bitvec![0; bounds2.volume() as usize];

        Board {
            bounds2,
            block,
            wire,
            empty_points,
        }
    }

    pub fn put(&mut self, p: IVec2, c: char) -> Result<(), ()> {
        // Handle connections without extra machinery by blowing up the
        // coordinates by 2.
        let p2 = p * 2 + ivec2(1, 1);
        debug_assert!(self.bounds2.contains(p2));
        match c {
            '.' => {}
            '|' => {
                self.join(p2, 0b1010)?;
            }
            '-' => {
                self.join(p2, 0b0101)?;
            }
            'F' => {
                self.join(p2, 0b0011)?;
            }
            '7' => {
                self.join(p2, 0b0110)?;
            }
            'L' => {
                self.join(p2, 0b1001)?;
            }
            'J' => {
                self.join(p2, 0b1100)?;
            }
            '#' => {
                self.block.set(self.bounds2.idx(p2), true);
                self.empty_points -= 1;
            }
            _ => panic!("Bad char {c}"),
        }

        Ok(())
    }

    fn join(&mut self, p2: IVec2, mask: u8) -> Result<(), ()> {
        self.wire.set(self.bounds2.idx(p2), true);
        self.empty_points -= 1;

        let mut connected_points = 0;
        for (i, v) in DIR_4_32.iter().enumerate() {
            if ((1 << i) as u8) & mask != 0 {
                let q = p2 + *v;
                self.wire.set(self.bounds2.idx(q), true);
                let q2 = p2 + *v * 2;
                if self.bounds2.contains(q2) && self.wire[self.bounds2.idx(q2)]
                {
                    connected_points += 1;
                }
            }
        }

        if !self.is_complete() && connected_points >= 2 && self.is_loop(p2) {
            Err(())
        } else {
            Ok(())
        }
    }

    fn connect_mask(&self, p2: IVec2) -> u8 {
        //  3
        // 2 0
        //  1
        DIR_4_32
            .iter()
            .enumerate()
            .map(|(i, v)| (self.wire[self.bounds2.idx(p2 + *v)] as u8) << i)
            .sum()
    }

    fn cost_at(&self, p2: IVec2) -> i64 {
        debug_assert!(p2.x % 2 == 1 && p2.y % 2 == 1);
        let p = p2 / 2;
        if !self.wire[self.bounds2.idx(p2)] {
            return 0;
        }

        let mask = self.connect_mask(p2);
        let base = match mask {
            0b1010 => 2,
            0b0101 => 3,
            0b0011 => 5,
            0b0110 => 7,
            0b1001 => 11,
            0b1100 => 13,
            _ => panic!("Bad wiring {mask:b} at {p}"),
        };
        base * (p.y as i64 + 1 + p.x as i64 * 1000)
    }

    pub fn cost(&self) -> i64 {
        self.bounds2
            .into_iter()
            .filter_map(|p| {
                let p = IVec2::from(p);
                (p.x % 2 == 1 && p.y % 2 == 1 && self.wire[self.bounds2.idx(p)])
                    .then(|| self.cost_at(p))
            })
            .sum()
    }

    /// Mask of connections which wire at p2 must make.
    fn forced_mask(&self, p2: IVec2) -> u8 {
        DIR_4_32
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                self.wire[self.bounds2.idx(p2 + *v)].then_some(1 << i as u8)
            })
            .sum()
    }

    /// Mask of connections which wire at p2 can make.
    fn open_mask(&self, p2: IVec2) -> u8 {
        DIR_4_32
            .iter()
            .enumerate()
            .filter_map(|(i, v)| {
                let q2 = p2 + *v * 2;
                let idx = self.bounds2.idx(q2);
                (self.bounds2.contains(q2)
                    && !self.wire[idx]
                    && !self.block[idx])
                    .then_some(1 << i)
            })
            .sum()
    }

    /// List all wire configurations allowed in pos.
    fn options(&self, p2: IVec2) -> Vec<u8> {
        debug_assert!(p2.x % 2 == 1 && p2.y % 2 == 1);

        if self.wire[self.bounds2.idx(p2)] || self.block[self.bounds2.idx(p2)] {
            return Vec::new();
        }

        let forced = self.forced_mask(p2);
        let allowed = self.open_mask(p2) | forced;

        (0u8..16)
            .filter(|&p| {
                p.count_ones() == 2
                    && (p & allowed) == p
                    && (p & forced) == forced
            })
            .collect()
    }

    fn points(&self) -> impl Iterator<Item = IVec2> + '_ {
        self.bounds2.into_iter().filter_map(|p| {
            let p = IVec2::from(p);
            (p.x % 2 == 1 && p.y % 2 == 1).then_some(p)
        })
    }

    // Wires need to run along the edge,
    pub fn repair(&mut self) -> Result<(), ()> {
        loop {
            let mut n = 0;
            for p2 in self.points().collect::<Vec<_>>() {
                let opts = self.options(p2);
                if opts.len() == 1 {
                    self.join(p2, opts[0])?;
                    n += 1;
                }
            }

            if n == 0 {
                break;
            }
        }
        Ok(())
    }

    pub fn is_complete(&self) -> bool {
        self.empty_points == 0
    }

    fn trace(&self, p2: IVec2) -> impl Iterator<Item = IVec2> + '_ {
        DIR_4_32.iter().filter_map(move |&v| {
            self.wire[self.bounds2.idx(p2 + v)].then_some(p2 + v)
        })
    }

    fn is_end(&self, p2: IVec2) -> bool {
        self.wire[self.bounds2.idx(p2)]
            && DIR_4_32
                .iter()
                .filter(|&v| self.wire[self.bounds2.idx(p2 + v)])
                .count()
                < 2
    }

    fn is_loop(&self, p2: IVec2) -> bool {
        !bfs(|&p| self.trace(p), &p2).any(|(p2, _)| self.is_end(p2))
    }

    pub fn neighbors(&self) -> Vec<Board> {
        let mut ret = Vec::new();

        if self.is_complete() {
            return ret;
        }

        let mut pos = ivec2(-1, -1);
        let mut forced = 0;

        // Find an empty space next to a wire.
        for p2 in self.points() {
            // Must be an open spot.
            if self.wire[self.bounds2.idx(p2)]
                || self.block[self.bounds2.idx(p2)]
            {
                continue;
            }

            forced = self.forced_mask(p2);
            // Must have exactly one wire connection.
            if forced.count_ones() != 1 {
                continue;
            }

            pos = p2;
            break;
        }

        // No points left.
        if pos == ivec2(-1, -1) {
            return ret;
        }

        let allowed = self.open_mask(pos) | forced;

        for mask in 0u8..16 {
            if mask.count_ones() != 2
                || mask & forced != forced
                || mask & allowed != mask
            {
                continue;
            }

            let mut b = self.clone();

            // Fail if either the join or the repair makes a loop too early.
            if let Err(_) = b.join(pos, mask) {
                continue;
            }

            if let Err(_) = b.repair() {
                continue;
            }

            ret.push(b);
        }

        ret
    }
}

impl std::fmt::Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.bounds2.height() {
            for x in 0..self.bounds2.width() {
                if self.block[self.bounds2.idx([x, y])] {
                    write!(f, "X")?;
                } else if self.wire[self.bounds2.idx([x, y])] {
                    write!(f, "*")?;
                } else if x % 2 == 1 && y % 2 == 1 {
                    write!(f, ".")?;
                } else {
                    write!(f, " ")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn main() {
    let mut bounds = Rect::default();
    let chars: HashMap<IVec2, char> = stdin_grid_iter(&mut bounds)
        .map(|(p, c)| (p.into(), c))
        .collect();

    let mut board = Board::new(bounds.p1.into());
    for (p, c) in chars {
        board.put(p, c).unwrap();
    }

    board.repair().unwrap();
    println!("{}", board.cost());

    for (b, _) in bfs(|b| b.neighbors(), &board) {
        if b.is_complete() {
            println!("{}", b.cost());
            break;
        }
    }
}
