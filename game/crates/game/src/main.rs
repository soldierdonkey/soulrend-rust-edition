use std::process::ExitCode;

use data::assets;

mod app;
mod config;
mod controls;
mod frame;
mod in_game;
mod input_state;
mod menu;
mod runtime;
mod state;
mod tooltip;

fn main() -> ExitCode {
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
