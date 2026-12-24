use std::process::ExitCode;

use data::assets;
use data::check::check_assets;
use data::params::Params;

use crate::args::{Args, ArgsError, Check, USAGE};

mod app;
mod args;
mod config;
mod controls;
mod frame;
mod frame_log;
mod headless;
mod in_game;
mod input_state;
mod menu;
mod replay;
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
        Err(error) => return bad_command_line(&error),
    };
    if args.help {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if let Some(Check::Assets) = args.check {
        return report_assets();
    }

    for error in assets::init() {
        eprintln!("{error}");
    }
    if let Err(error) = args.check_keys() {
        return bad_command_line(&error);
    }
    let params = match &args.data {
        Some(folder) => Params::from_dir(folder).inspect(|_| {
            let folder = folder.display();
            eprintln!("Using params.ron in '{folder}', not the game's own.");
        }),
        None => Params::embedded(),
    };
    let result = params.and_then(|params| {
        if args.headless {
            headless::run(&args, params)
        } else {
            app::run(&args, params)
        }
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn bad_command_line(error: &ArgsError) -> ExitCode {
    eprintln!("{error}\n\n{USAGE}");
    ExitCode::from(BAD_COMMAND_LINE)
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
