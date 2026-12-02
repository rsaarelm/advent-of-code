use aoc::prelude::*;

fn measure(s: &[i64]) -> i64 {
    let mut p = 0;

    for &c in s {
        let x = p % 6;
        let c = if c <= x { c + 6 } else { c };
        p += c - x;
    }

    p
}

fn main() {
    let input = stdin_string();
    let mut input = input
        .chars()
        .map(|c| "roygbv".find(c).expect("Bad char") as i64)
        .collect::<Vec<_>>();

    println!("{}", measure(&input));
    // Sort into groups by distance gained from red waypoint.
    input.sort_by_key(|a| (6 - a) % 6);
    println!("{}", measure(&input));
}
