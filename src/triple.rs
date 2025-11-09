use crate::gcd::gcd;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PythagoreanTriple {
    pub a: u64,
    pub b: u64,
    pub c: u64,
}

impl PartialOrd for PythagoreanTriple {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PythagoreanTriple {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.c.cmp(&other.c) {
            std::cmp::Ordering::Equal => self.a.cmp(&other.a),
            o => o,
        }
    }
}

impl From<PtIndex> for PythagoreanTriple {
    fn from(i: PtIndex) -> Self {
        Self {
            a: i.a(),
            b: i.b(),
            c: i.c(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PtIndex {
    pub s: u64,
    pub t: u64,
}

impl PtIndex {
    pub fn is_primitive(&self) -> bool {
        gcd(self.s, self.t) == 1
    }

    pub fn a(&self) -> u64 {
        self.s * self.t
    }

    pub fn b(&self) -> u64 {
        (self.s - self.t) * (self.s + self.t) / 2
    }
    pub fn c(&self) -> u64 {
        (self.s * self.s + self.t * self.t) / 2
    }
}
