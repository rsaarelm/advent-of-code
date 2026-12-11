use std::ops::Range;

use lazy_regex::regex_captures;

use aoc::prelude::*;

#[derive(Default, Debug)]
struct IntervalSet(Vec<Range<i64>>);

impl FromIterator<Range<i64>> for IntervalSet {
    fn from_iter<T: IntoIterator<Item = Range<i64>>>(iter: T) -> Self {
        let mut ret = Self::default();
        for i in iter.into_iter() {
            ret.insert(i);
        }
        ret
    }
}

impl IntervalSet {
    fn insert(&mut self, mut r: Range<i64>) {
        // Remove overlapping existing parts.
        if r.end <= r.start {
            return;
        }

        let mut i = 0;
        while i < self.0.len() && self.0[i].start < r.end {
            // No overlap, but we haven't reached the new range's area yet.
            if self.0[i].end < r.start {
                i += 1;
                continue;
            }

            // At least the left side of self.0[i] is now within r

            if self.0[i].start < r.start {
                r.start = self.0[i].start;
            }

            let a = self.0.remove(i);
            if a.end > r.end {
                r.end = a.end;
            }
        }

        self.0.push(r);
        self.0.sort_by_key(|a| a.start);
    }

    fn len(&self) -> usize {
        self.0.iter().map(|r| (r.end - r.start) as usize).sum()
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Op {
    Add(i64),
    Sub(i64),
}

use Op::*;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Cond {
    Lt(i64),
    Gt(i64),
}

use Cond::*;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
struct Inst {
    op: Op,
    cond: Option<Cond>,
}

impl Inst {
    fn apply(&self, acc: i64) -> i64 {
        if !self.allows(acc) {
            return acc;
        }

        match self.op {
            Add(n) => acc + n,
            Sub(n) => n - acc,
        }
    }

    fn allows(&self, acc: i64) -> bool {
        match self.cond {
            Some(Lt(n)) => acc < n,
            Some(Gt(n)) => acc > n,
            _ => true,
        }
    }

    fn inverse_op(&self, range: &Range<i64>) -> Range<i64> {
        let mut args = vec![range.start, range.end - 1];

        for x in args.iter_mut() {
            *x = match self.op {
                Add(n) => *x - n,
                Sub(n) => n - *x,
            }
        }

        args.sort();
        args[1] += 1;
        args[0]..args[1]
    }

    /// For input values that passed through the filter.
    fn clip(&self, range: &Range<i64>) -> Range<i64> {
        match self.cond {
            Some(Lt(n)) => range.start..range.end.min(n),
            Some(Gt(n)) => range.start.max(n + 1)..range.end,
            _ => range.clone()
        }
    }

    /// Values caught in the filter, outputs that just pass through the
    /// instruction.
    fn reverse_clip(&self, range: &Range<i64>) -> Range<i64> {
        match self.cond {
            Some(Lt(n)) => range.start.max(n)..range.end,
            Some(Gt(n)) => range.start..range.end.min(n + 1),
            _ => 0..0
        }
    }

    fn inverses(&self, range: &Range<i64>) -> Vec<Range<i64>> {
        vec![
            self.clip(&self.inverse_op(&range)),
            self.reverse_clip(&range)
        ]
    }
}

impl FromStr for Inst {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let op;
        let cond;
        if let Some((_, amt, _, cmp, thres)) = regex_captures!(
            r"^acc = acc \+ (-?\d+)( if acc ([<>]) (-?\d+))?$",
            s
        ) {
            op = Op::Add(amt.parse().unwrap());
            cond = match (cmp, thres) {
                ("<", thres) => Some(Lt(thres.parse().unwrap())),
                (">", thres) => Some(Gt(thres.parse().unwrap())),
                _ => None,
            };
        } else if let Some((_, amt, _, cmp, thres)) = regex_captures!(
            r"^acc = (-?\d+) - acc( if acc ([<>]) (-?\d+))?$",
            s
        ) {
            op = Op::Sub(amt.parse().unwrap());
            cond = match (cmp, thres) {
                ("<", thres) => Some(Lt(thres.parse().unwrap())),
                (">", thres) => Some(Gt(thres.parse().unwrap())),
                _ => None,
            };
        } else {
            return Err(());
        }

        Ok(Inst { op, cond })
    }
}

fn main() {
    let input: Vec<Inst> = stdin_lines_as().collect();

    println!("{}", input.iter().fold(2026, |acc, op| op.apply(acc)));

    // P2
    let mut vals = IntervalSet(vec![2026..2027]);

    // Work backwards from the answer, and use answer intervals so the sets
    // don't blow up.
    for inst in input.iter().rev() {
        vals = vals.0.iter().flat_map(|a| inst.inverses(a)).collect();
    }

    println!("{}", vals.len());
}
