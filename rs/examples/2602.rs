use aoc::prelude::*;

/// Offset of the color on the travel line.
fn offset(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("bad char"),
    }
}

fn measure(s: &str) -> i64 {
    let mut p = 0;

    for c in s.chars() {
        let x = p % 6;
        let mut c = offset(c);
        if c <= x {
            c += 6;
        }
        p += c - x;
    }

    p
}

// How good is each color group for the P2 optimized travel mode.
fn value(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => panic!("bad char"),
    }
}

fn main() {
    let input = stdin_string();
    println!("{}", measure(&input));

    let mut input2 = input.chars().collect::<Vec<_>>();
    input2.sort_by_key(|c| value(*c));
    let input2: String = input2.into_iter().collect();
    println!("{}", measure(&input2));
}
