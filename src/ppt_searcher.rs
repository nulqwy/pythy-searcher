use crate::{pti_searcher::PtiSearcher, triple::PythagoreanTriple};

pub struct PptSearcher {
    pti_searcher: PtiSearcher,
    max_c: Option<u64>,
}

impl PptSearcher {
    pub fn new(max_c: Option<u64>) -> Self {
        Self {
            max_c,
            ..Default::default()
        }
    }
}

impl Default for PptSearcher {
    fn default() -> Self {
        Self {
            pti_searcher: Default::default(),
            max_c: None,
        }
    }
}

impl Iterator for PptSearcher {
    type Item = PythagoreanTriple;

    fn next(&mut self) -> Option<Self::Item> {
        Some(
            self.pti_searcher
                .by_ref()
                .take_while(|pti| self.max_c.map_or(true, |max| pti.c() <= max))
                .find(|pti| pti.i().is_primitive())?
                .into(),
        )
    }
}
