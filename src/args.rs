use std::path::PathBuf;

const HELP: &str = r#"\
A pythagorean triples searcher

Output format: a, b, c
Where a is short leg, b is long leg and c is hypthenuse.

USAGE:
    pythy-searcher [FLAGS] [OPTIONS]

FLAGS:
    --help, -h     Prints the help message

OPTIONS
    --output   Where to save the result (default to stdout)
    --upto     The upper limit for the hypothenuse
    --count    The upper limit for the count of truples

"#;

pub struct SearcherArgs {
    pub output: Option<PathBuf>,
    pub upto: Option<u64>,
    pub limit: Option<usize>,
}

pub fn parse_args() -> Result<SearcherArgs, pico_args::Error> {
    let mut pargs = pico_args::Arguments::from_env();

    if pargs.contains(["-h", "--help"]) {
        print!("{HELP}");
        std::process::exit(0);
    }

    Ok(SearcherArgs {
        output: pargs.opt_value_from_str("--output")?,
        upto: pargs.opt_value_from_str("--upto")?,
        limit: pargs.opt_value_from_str("--limit")?,
    })
}
