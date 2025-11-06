use std::collections::{HashMap, HashSet};

mod args;

struct PrimeSearcher {
    last_checked: u64,
    primes: Vec<u64>,
    primes_pos: HashMap<u64, usize>,
}

impl Default for PrimeSearcher {
    fn default() -> Self {
        Self {
            last_checked: 3,
            primes: vec![2, 3],
            primes_pos: HashMap::from([(2, 0), (3, 1)]),
        }
    }
}

impl PrimeSearcher {
    pub fn find(&mut self, max: u64) -> &[u64] {
        if max == 1 {
            return &[];
        }

        if self.primes.last().copied().expect("default has some") < max && max < self.last_checked {
            return &self.primes;
        }

        if let Some(i) = self.primes_pos.get(&max).copied() {
            return &self.primes[..=i];
        }

        for i in (1..self.primes.len()).rev() {
            if self.primes[i - 1] < max && max < self.primes[i] {
                return &self.primes[..i];
            }
        }

        for n in self.last_checked..=max {
            if self.primes.iter().any(|p| n % p == 0) {
                continue;
            }

            self.primes_pos.insert(n, self.primes.len());
            self.primes.push(n);
        }

        self.last_checked = max;

        &self.primes
    }
}

fn check_pythogarean(a: u64, b: u64, c: u64) -> bool {
    a * a + b * b == c * c
}

struct PyTripleSearcher {
    prime_searcher: PrimeSearcher,
    upto: Option<u64>,
    c: u64,
    b: u64,
    a: u64,
}

impl PyTripleSearcher {
    fn new(prime_searcher: PrimeSearcher, upto: Option<u64>) -> Self {
        Self {
            prime_searcher,
            upto,
            ..Default::default()
        }
    }

    fn find_partial_factors(&mut self, n: u64) -> impl Iterator<Item = u64> {
        self.prime_searcher
            .find(n)
            .iter()
            .copied()
            .filter(|p| self.c % p == 0)
    }
}

impl Default for PyTripleSearcher {
    fn default() -> Self {
        Self {
            prime_searcher: Default::default(),
            upto: None,
            c: 2,
            b: 2,
            a: 1,
        }
    }
}

impl Iterator for PyTripleSearcher {
    type Item = (u64, u64, u64);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.a == 1 {
                if self.b == 2 {
                    if let Some(limit) = self.upto
                        && self.c == limit
                    {
                        return None;
                    }

                    self.c += 1;

                    self.b = self.c - 1;
                } else {
                    self.b -= 1;
                }

                self.a = self.b - 1;
            } else {
                self.a -= 1;
            }

            let (a, b, c) = (self.a, self.b, self.c);

            if !check_pythogarean(a, b, c) {
                continue;
            }

            let primes_c = self.find_partial_factors(self.c).collect::<HashSet<_>>();
            let primes_b = self.find_partial_factors(self.b).collect::<HashSet<_>>();
            let mut primes_a = self.find_partial_factors(self.a);

            let primes_cb = &primes_c & &primes_b;

            if primes_a.all(|f| !primes_cb.contains(&f)) {
                break Some((a, b, c));
            }
        }
    }
}

fn main() {
    let args = args::parse_args().unwrap_or_else(|err| {
        eprintln!("An error occured when parsing arguments: {err}");
        std::process::exit(1);
    });

    let pytriple_searcher = PyTripleSearcher::new(Default::default(), args.upto);

    if let Some(limit) = args.limit {
        for (a, b, c) in pytriple_searcher.take(limit) {
            println!("{a} {b} {c}");
        }
    } else {
        for (a, b, c) in pytriple_searcher {
            println!("{a} {b} {c}");
        }
    }
}
