use aoc::prelude::*;

fn extend(s: &mut String, n: usize) {
    let sub = s[n..2 * n + 1].to_owned();
    for c in sub.chars().rev() {
        s.push(c);
    }
}

fn main() {
    let input = stdin_string();
    let seed = input.split([' ', '\n']).nth(1).unwrap().trim();
    let &[start, length] = &numbers::<usize>(&input)[..] else {
        panic!()
    };

    let mut pw = seed.to_owned();
    for i in 0.. {
        if pw.len() >= start + length - 1 {
            break;
        }
        extend(&mut pw, i);
    }
    println!("{}", &pw[(start - 1)..(start - 1)+length]);
}
