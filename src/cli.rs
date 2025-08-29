use std::sync::OnceLock;

use clap::{Parser, Subcommand};
use serde;
use toml;

use super::manual::*;

static MANUAL_STR: &str = include_str!("../manual.toml");

#[derive(Parser, Debug)]
pub struct Args {
    #[arg(
        short,
        long,
        help = "Input files and operations. See `covar-plunderer manual` for more information."
    )]
    pub input_complex: Vec<String>,
    #[arg(
        short,
        long,
        help = "Output file. If not specified, output will be written to stdout."
    )]
    pub output_file: Option<String>,

    #[arg(
        short,
        long,
        help = "Verbose mode. Prints additional information during execution."
    )]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Option<Action>,
}

#[derive(Debug, Subcommand)]
pub enum Action {
    #[command(about = "Display the manual for covar-plunderer")]
    Manual {
        #[command(subcommand)]
        manual_list: ManualList,
    },
}

#[derive(Debug, Subcommand)]
pub enum ManualList {
    #[command(about = "Display manual for `--input-complex` parameter")]
    InputComplex,
}

static INPUT_COMPLEX_MANUAL: OnceLock<&str> = OnceLock::new();

impl ManualList {
    pub fn display_manual(&self) -> &str {
        match self {
            Self::InputComplex => INPUT_COMPLEX_MANUAL.get_or_init(|| &MANUAL.input_complex.manual),
        }
    }
}
