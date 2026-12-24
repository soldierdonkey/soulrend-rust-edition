# headless-render

Runs parts of the game from the command line with no player. Behaviour and what is built are in the spec: [headless-render](../spec/headless-render.md#status).

## Files

- `game/crates/game/src/args.rs`: `Args`, the parsed command line, and `USAGE`
- `game/crates/game/src/args/tests.rs`: its tests
- `game/crates/game/src/main.rs`: what each command line starts, and the exit codes (it belongs to [main-loop](main-loop.md))

## How it works

`main` gives `Args::parse` the command line before anything else, so nothing is loaded and no window is open. `Args::parse` prints nothing and never exits. On an `ArgsError`, `main` prints the error and `USAGE` to stderr and exits with code 2.

With `--check assets`, `main` prints what `data::check::check_assets` finds ([data](data.md)) and never calls `app::run`.

To add an option, add a field to `Args`, an arm to the `match` in `Args::parse`, and a line to `USAGE`.

## Config / tunables

None.

## Tests

- `args/tests.rs`: the default, `--check assets`, and the message for each kind of bad command line.
- By hand: the exit codes, with `cargo run -- --check assets` and bad command lines.

## Changes

- 2026-12-23: created, with `args.rs` and `--check assets`.

## Gotchas

- A command line with no options opens the game fullscreen.
