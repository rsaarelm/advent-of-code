use aoc::prelude::*;

fn loop_length(input: &str) -> usize {
    'search: for len in 1..input.len() {
        let mut matches = vec![None; len];

        for (i, c) in input.chars().enumerate() {
            let i = i % len;
            match (c, matches[i]) {
                ('?', _) => {}
                (c, None) => {
                    matches[i] = Some(c);
                }
                (c, Some(d)) if c != d => {
                    continue 'search;
                }
                _ => {}
            }
        }

        return len;
    }

    input.len()
}

fn main() {
    let input = stdin_lines().collect::<Vec<_>>();
    println!("{}", input.iter().map(|a| loop_length(a)).sum::<usize>());
    println!(
        "{}",
        loop_length(&input.iter().flat_map(|c| c.chars()).collect::<String>())
    );
}
