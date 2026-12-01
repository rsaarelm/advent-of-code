use aoc::prelude::*;

fn main() {
    let ret = histogram(stdin_lines_as::<i64>()).map(|(a, _)| a).collect::<Vec<_>>();
    println!("{}", ret.iter().take(3).product::<i64>());
    println!("{}", ret.iter().rev().take(3).product::<i64>());
}
