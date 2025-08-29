use clap::Parser;
use cli::Action;
use std::{io::Write, process::exit};

mod cli;
mod errors;
mod file;
mod manual;
mod parser;

fn main() {
    let args = cli::Args::parse();

    if args.verbose {
        unsafe {
            std::env::set_var("RUST_LOG", "debug");
        }
    } else {
        if std::env::var("RUST_LOG").is_err() {
            unsafe {
                std::env::set_var("RUST_LOG", "info");
            }
        }
    }
    env_logger::init();

    log::debug!("Arguments:\n{:#?}", args);

    if let Some(command) = args.command {
        match command {
            Action::Manual { manual_list } => {
                write!(std::io::stdout(), "{}", manual_list.display_manual()).unwrap();
            }
        }

        exit(0);
    }
}
