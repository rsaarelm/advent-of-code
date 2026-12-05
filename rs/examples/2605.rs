use lazy_regex::regex_captures;

use aoc::prelude::*;

#[derive(Copy, Clone, Debug)]
enum Button {
    Digit(char),
    Mul(i64),
    Div(i64),
    Subst(char, char),
    Oct,
    Bksp,
}

impl Button {
    pub fn apply(&self, num: i64) -> i64 {
        const LIMIT: i64 = 9999;

        debug_assert!(num <= LIMIT);
        let ret = match self {
            Button::Digit(x) => {
                let mut s = num.to_string();
                s.push(*x);
                s.parse().unwrap()
            }
            Button::Mul(x) => num * x,
            Button::Div(x) => num / x,
            Button::Subst(a, b) => num
                .to_string()
                .chars()
                .map(|c| if c == *a { *b } else { c })
                .collect::<String>()
                .parse()
                .unwrap(),
            Button::Oct => format!("{num:o}").parse().unwrap(),
            Button::Bksp => {
                let mut s = num.to_string();
                s.pop();
                if s.is_empty() {
                    0
                } else {
                    s.parse().unwrap()
                }
            }
        };

        if ret <= LIMIT {
            ret
        } else {
            num
        }
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use Button::*;
        if let Some((_, a)) = regex_captures!(r"\[(\d)\]", s) {
            Ok(Digit(a.chars().next().unwrap()))
        } else if let Some((_, a)) = regex_captures!(r"\[\*(\d+)\]", s) {
            Ok(Mul(a.parse().unwrap()))
        } else if let Some((_, a)) = regex_captures!(r"\[/(\d+)\]", s) {
            Ok(Div(a.parse().unwrap()))
        } else if let Some((_, a, b)) = regex_captures!(r"\[(\d)->(\d)]", s) {
            Ok(Subst(a.chars().next().unwrap(), b.chars().next().unwrap()))
        } else if s == "[oct]" {
            Ok(Oct)
        } else if s == "[bksp]" {
            Ok(Bksp)
        } else {
            Err(())
        }
    }
}

fn main() {
    let input = stdin_string();
    let buttons = input
        .split(" ")
        .map(|a| a.parse().unwrap())
        .collect::<Vec<Button>>();

    println!(
        "{}",
        bfs(
            |&n| buttons.iter().map(|b| b.apply(n)).collect::<Vec<_>>(),
            &0i64
        )
        .filter_map(|(n, len)| (len <= 3).then_some(n))
        .sum::<i64>()
    );

    println!(
        "{}",
        bfs(
            |&n| buttons.iter().map(|b| b.apply(n)).collect::<Vec<_>>(),
            &0i64
        )
        .map(|(n, _)| n)
        .sum::<i64>()
    );
}
