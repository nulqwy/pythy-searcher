use std::{
    cmp::{Ordering, Reverse},
    collections::BinaryHeap,
};

use crate::triple::{PtIndex, PythagoreanTriple};

#[derive(Debug, Clone)]
pub struct PtiSearcher {
    lines: BinaryHeap<Line>,
}

impl Default for PtiSearcher {
    fn default() -> Self {
        Self {
            lines: BinaryHeap::from([Default::default()]),
        }
    }
}

impl Iterator for PtiSearcher {
    type Item = IntermediatePtIndex;

    fn next(&mut self) -> Option<Self::Item> {
        let line = self.lines.pop().expect("there will always be another line");

        if let Some(new) = line.next_line() {
            self.lines.push(new);
        }

        if let Some(next) = line.next_item() {
            self.lines.push(next);
        }

        Some(line.cur)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Line {
    cur: IntermediatePtIndex,
    max_t: u64,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            cur: PtIndex { s: 3, t: 1 }.into(),
            max_t: 1,
        }
    }
}

impl Line {
    fn next_line(&self) -> Option<Self> {
        (self.cur.i().t == 1).then(|| Self {
            cur: PtIndex {
                s: self.cur.i().s + 2,
                t: 1,
            }
            .into(),
            max_t: self.cur.i().s,
        })
    }

    fn next_item(&self) -> Option<Self> {
        (self.cur.i().t != self.max_t).then(|| Self {
            cur: PtIndex {
                s: self.cur.i().s,
                t: self.cur.i().t + 2,
            }
            .into(),
            max_t: self.max_t,
        })
    }
}

impl PartialOrd for Line {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Line {
    fn cmp(&self, other: &Self) -> Ordering {
        Reverse(self.cur).cmp(&Reverse(other.cur))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntermediatePtIndex {
    i: PtIndex,
    a: u64,
    c: u64,
}

impl IntermediatePtIndex {
    pub fn i(&self) -> PtIndex {
        self.i
    }

    pub fn a(&self) -> u64 {
        self.a
    }

    pub fn c(&self) -> u64 {
        self.c
    }
}

impl From<PtIndex> for IntermediatePtIndex {
    fn from(i: PtIndex) -> Self {
        Self {
            i,
            a: i.a(),
            c: i.c(),
        }
    }
}

impl PartialOrd for IntermediatePtIndex {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for IntermediatePtIndex {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.c.cmp(&other.c) {
            Ordering::Equal => self.a.cmp(&other.a),
            o => o,
        }
    }
}

impl From<IntermediatePtIndex> for PythagoreanTriple {
    fn from(t: IntermediatePtIndex) -> Self {
        Self {
            a: t.a,
            b: t.i.b(),
            c: t.c,
        }
    }
}
