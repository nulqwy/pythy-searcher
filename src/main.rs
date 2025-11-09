// the part with s, t is taken from https://arxiv.org/pdf/1004.3770

use crate::{ppt_searcher::PptSearcher, triple::PythagoreanTriple};

mod args;
pub(crate) mod gcd;
pub mod ppt_searcher;
pub mod pti_searcher;
pub mod triple;

fn main() {
    let args = args::parse_args().unwrap_or_else(|err| {
        eprintln!("An error occured when parsing arguments: {err}");
        std::process::exit(1);
    });

    let ptt_searcher = PptSearcher::new(args.upto);

    if let Some(limit) = args.limit {
        for (i, PythagoreanTriple { a, b, c }) in ptt_searcher.take(limit).enumerate() {
            println!("{}, {a}, {b}, {c}", i + 1);
        }
    } else {
        for (i, PythagoreanTriple { a, b, c }) in ptt_searcher.enumerate() {
            println!("{}, {a}, {b}, {c}", i + 1);
        }
    }
}
