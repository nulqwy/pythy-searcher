const HELP: &str = r#"\
A pythagorean triples searcher

Output format: n, a, b, c
Where n is index (starting with 1), a & b are legs and c is a hypotenuse.

USAGE:
    pythy-searcher [FLAGS] [OPTIONS]

FLAGS:
    --help, -h     Prints the help message

OPTIONS
    --upto     The upper limit for the hypotenuse
    --limit    The upper limit for the count of triples

"#;

#[derive(Debug)]
pub struct SearcherArgs {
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
        upto: pargs.opt_value_from_str("--upto")?,
        limit: pargs.opt_value_from_str("--limit")?,
    })
}
