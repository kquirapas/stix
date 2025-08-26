use clap::{
    crate_authors, crate_description, crate_name, crate_version, value_parser, Arg, Command,
    ValueEnum,
};
use std::sync::Arc;

#[derive(Clone, Debug, Default, Eq, Ord, PartialEq, PartialOrd, ValueEnum)]
pub enum Runners {
    #[default]
    SolanaProgramTest,
    LiteSvm,
    Mollusk,
}

pub trait Parser: 'static {}
pub trait Runner: 'static {}

pub struct TestEnvironment {
    parser: Arc<dyn Parser>,
    runner: Arc<dyn Runner>,
}

impl TestEnvironment {
    pub fn new(parser: impl Parser, runner: impl Runner) -> Self {
        Self {
            parser: Arc::new(parser),
            runner: Arc::new(runner),
        }
    }
}

fn main() {
    let matches = Command::new(crate_name!())
        .about(crate_description!())
        .author(crate_authors!())
        .version(crate_version!())
        .arg(
            Arg::new("idl")
                .value_name("IDL")
                .long("idl")
                .short('i')
                .help("Path to your program's IDL")
                .required(true),
        )
        .arg(
            Arg::new("runner")
                .value_name("RUNNER")
                .long("runner")
                .short('r')
                .help("Solana test runner to use")
                .required(true)
                .value_parser(value_parser!(Runners)),
        )
        .get_matches();
}

pub struct SolanaProgramTest {}
