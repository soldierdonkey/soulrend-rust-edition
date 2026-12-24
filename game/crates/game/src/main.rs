use std::process::ExitCode;

use data::assets;
use data::check::check_assets;

use crate::args::{Args, Check, USAGE};

mod app;
mod args;
mod config;
mod controls;
mod frame;
mod in_game;
mod input_state;
mod menu;
mod runtime;
mod state;
mod tick_clock;
mod tooltip;

/// The exit code of a bad command line (docs/spec/headless-render.md#exit-codes).
const BAD_COMMAND_LINE: u8 = 2;

fn main() -> ExitCode {
    let args = std::env::args_os().skip(1);
    let args = match Args::parse(args.map(|arg| arg.to_string_lossy().into_owned())) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{error}\n\n{USAGE}");
            return ExitCode::from(BAD_COMMAND_LINE);
        }
    };
    match args.check {
        Some(Check::Assets) => report_assets(),
        None => open_game(),
    }
}

/// The problems go to stdout, one a line, and how many there are to stderr.
fn report_assets() -> ExitCode {
    let problems = check_assets();
    for problem in &problems {
        println!("{problem}");
    }
    eprintln!("Problems found in the assets: {}", problems.len());
    if problems.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn open_game() -> ExitCode {
    for error in assets::init() {
        eprintln!("{error}");
    }
    match app::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
