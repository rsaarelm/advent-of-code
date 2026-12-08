use aoc::prelude::*;

fn get(seed: &str, idx: usize) -> char {
    // Base case.
    if idx < seed.len() {
        return seed.chars().nth(idx).unwrap();
    }

    let extension = idx - seed.len() + 1;
    // Figure out generation for this extension.

    // Generation n produces length increase by sum formula
    // Σi = (n(n+1)) / 2
    //
    // Solve Σi >= e (extension) for n:
    //
    // (n^2 + n) / 2 > e  =>
    // n = ceil((-1 + sqrt(1 + 8e)) / 2)
    //
    // First generation is n=1.

    // Generation number, also length of this generation's string suffix.
    let n =
        ((-1.0 + (1.0 + 8.0 * extension as f64).sqrt()) / 2.0).ceil() as usize;
    debug_assert!(n >= 1);

    // Index where the reversed string is written.
    let output = seed.len() + ((n - 1) * n) / 2;
    debug_assert!(idx >= output);

    // Index where the string is read from.
    let input = n - 1;

    let offset = idx - output;

    // Recurse.
    get(seed, input + n - offset - 1)
}

fn main() {
    let input = stdin_string();
    let seed = input.split([' ', '\n']).nth(1).unwrap().trim();
    let &[start, length] = &numbers::<usize>(&input)[..] else {
        panic!()
    };

    for i in (start - 1)..(start - 1 + length) {
        print!("{}", get(seed, i));
    }
    println!();

    // P2
    let start = start + 100000000000000;
    for i in (start - 1)..(start - 1 + length) {
        print!("{}", get(seed, i));
    }
    println!();
}
