# headless-render-sim-run

Run the simulation from the command line with no window, and print what happened. It is the tool an agent uses most: it answers "did it land, did the wall stop it, where did it end up" without a picture.

- **Feature:** `headless-render` ([doc](../features/headless-render.md))
- **Added:** 2026-12-22
- **Progress:** 10/11 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --ticks 120` prints the state at tick 120 as parseable text, the same on every run, over SSH with no display.

## Steps

- [x] Settle the output's format: RON (the Headless formats row in [decisions](../decisions.md#decisions)).
- [x] Add `--headless`, `--ticks N` (default 60) and `--help` to `args.rs`. A bad command line prints the usage and exits 2.
- [x] Add `headless.rs`: init the assets, make the instance, call `sim::step` N times with empty `Actions`, and dump the state.
- [x] The dump: the scene, the tick, a digest of the state, and for each creature its position, velocity and `is_grounded`. Give its types `Serialize`.
- [x] Add `--every N`, which dumps each Nth tick, one line each, so a path can be followed.
- [x] Add `--hold left,up` for simple input held through the run, so no script file is needed for "walk right for a second".
- [x] Keep stdout for the result: the `println!`s in `generate_hills` and `swap_slots_safe` move behind the debug flag or to stderr. The registry dump at start-up is in `app.rs`, which a headless run doesn't reach.
- [x] Exit 1 with a message, not a panic's backtrace, when the assets or the instance fail.
- [x] Tests: the default run's exit code and output, two runs equal, and each bad command line exits 2.
- [x] Mark it built in [the status table](../spec/headless-render.md#status).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs` (new), `game/crates/game/tests/headless.rs` (new), `game/crates/game/src/main.rs`
- `game/crates/sim/src/digest.rs` (new)
- `game/crates/sim/src/terrain/hills.rs`, `game/crates/sim/src/player/inventory.rs`

## Notes

- 2026-12-23: Inferred: only making the instance is caught (mirrors `game/crates/game/src/app.rs`, which catches a panic while the window opens). A panic in a tick is a bug, so it keeps its backtrace and exits 101.
- 2026-12-23: Inferred: `--hold` takes `left`, `right`, `up` and `down`, and no dash, which `game/crates/game/src/controls.rs` sets on the press only. Opposite directions are an error, though A and D together cancel out in the game: on a command line they are a mistake.
- 2026-12-23: Inferred: `--every N` prints tick 0, each multiple of N, and always the last tick (from this todo's "so a path can be followed"; nothing in the repo to mirror).
- 2026-12-23: Inferred: only the dump's own types, in `headless.rs`, derive `Serialize` (mirrors `sim`'s manifest, which has no `ron`). `creatures` names the player by `Player::name`.
- 2026-12-23: Inferred: an option that needs `--headless` is an error without it, and so is `--check` with `--headless` (mirrors exit code 2 in [the spec](../spec/headless-render.md#exit-codes)). `--help` anywhere wins, and its usage goes to stdout, since it is the result.
- 2026-12-23: Inferred: the digest is `Instance::digest` in `sim`, so tests, scenes and replays share it (mirrors `game/crates/sim/src/step.rs`). It hashes `Debug` text, which every type under `Player` derives, with FNV-1a, whose values are published, unlike the standard library's hasher. It is promised only on one source, toolchain and system (mirrors [replays](../spec/debug-tools.md#replays)).
- 2026-12-23: Inferred: `generate_hills` prints to stderr, and a slot swap prints behind the debug flag (mirrors `game/crates/game/src/tooltip.rs`). Behind the flag, the generator's line would never show: the flag is set only while a frame is drawn. So a headless run always has that line on stderr.
- 2026-12-22: after [main-loop-fixed-tick](main-loop-fixed-tick.md), which gives it `sim::step` and `Instance::new`. `Player::new` works. `args.rs` exists since 2026-12-23 ([headless-render](../features/headless-render.md)).
