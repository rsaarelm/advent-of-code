use lazy_regex::regex_captures;
use nalgebra::{DMatrix, DVector};

use aoc::prelude::*;

#[derive(Clone, Eq, PartialEq, Debug)]
enum Loc {
    At(String, I64Vec2),
    From(String, I64Vec2, String),
    Between(String, String, String),
}

use Loc::*;

impl Loc {
    fn names(&self) -> Vec<&str> {
        match self {
            At(n, _) => vec![n],
            From(n, _, a) => vec![n, a],
            Between(n, a, b) => vec![n, a, b],
        }
    }
}

impl std::fmt::Display for Loc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            At(name, pos) => write!(f, "{name} is at {pos}"),
            From(name, delta, a) => write!(f, "{name} is {delta} from {a}"),
            Between(name, a, b) => write!(f, "{name} is between {a} and {b}"),
        }
    }
}

impl FromStr for Loc {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Loc::*;

        if let Some((_, n, x, y)) =
            regex_captures!(r"^(\w+) is at (\d+),(\d+)$", s)
        {
            Ok(At(
                n.to_owned(),
                i64vec2(x.parse().unwrap(), y.parse().unwrap()),
            ))
        } else if let Some((_, n, x, y, a)) =
            regex_captures!(r"^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$", s)
        {
            Ok(From(
                n.to_owned(),
                i64vec2(x.parse().unwrap(), y.parse().unwrap()),
                a.to_owned(),
            ))
        } else if let Some((_, n, a, b)) =
            regex_captures!(r"^(\w+) is between (\w+) and (\w+)$", s)
        {
            // Normalize a and b's order to make case analysis in
            // `find_equality` simpler.
            Ok(Between(
                n.to_owned(),
                (a.min(b)).to_owned(),
                (a.max(b)).to_owned(),
            ))
        } else {
            Err(())
        }
    }
}

fn main() {
    let input: Vec<Loc> = stdin_lines_as().collect();

    let mut vars: HashMap<String, usize> = HashMap::default();

    for n in input.iter().flat_map(|a| a.names()) {
        if !vars.contains_key(n) {
            vars.insert(n.to_owned(), vars.len());
        }
    }

    // Build linear equations out of the input. Each element has x,y so sizes
    // are doubled.
    let h = input.len() * 2;
    let w = vars.len() * 2;

    let mut ans = vec![0.0; h];
    let mut mtx = vec![0.0; h * w];

    for (i, a) in input.iter().enumerate() {
        let (ix, iy) = (i * 2, i * 2 + 1);
        match a {
            At(n, pos) => {
                mtx[ix * w + vars[n] * 2] = 1.0;
                ans[ix] = pos.x as f64;

                mtx[iy * w + vars[n] * 2 + 1] = 1.0;
                ans[iy] = pos.y as f64;
            }
            From(n, delta, a) => {
                mtx[ix * w + vars[n] * 2] = 1.0;
                mtx[ix * w + vars[a] * 2] = -1.0;
                ans[ix] = delta.x as f64;

                mtx[iy * w + vars[n] * 2 + 1] = 1.0;
                mtx[iy * w + vars[a] * 2 + 1] = -1.0;
                ans[iy] = delta.y as f64;
            }
            Between(n, a, b) => {
                mtx[ix * w + vars[n] * 2] = -2.0;
                mtx[ix * w + vars[a] * 2] = 1.0;
                mtx[ix * w + vars[b] * 2] = 1.0;

                mtx[iy * w + vars[n] * 2 + 1] = -2.0;
                mtx[iy * w + vars[a] * 2 + 1] = 1.0;
                mtx[iy * w + vars[b] * 2 + 1] = 1.0;
            }
        }
    }

    let m = DMatrix::from_row_slice(h, w, &mtx);
    let a = DVector::from_row_slice(&ans);

    let s: Vec<f64> = m
        .svd(true, true)
        .solve(&a, 1.0e-12)
        .expect("Solution failed")
        .data
        .into();

    // P1
    if let Some(n) = vars.get("SHOVEL") {
        println!("{},{}", s[n * 2].round(), s[n * 2 + 1].round());
    }

    // P2
    if let Some(n) = vars.get("X") {
        println!("{},{}", s[n * 2].round(), s[n * 2 + 1].round());
    }
}
