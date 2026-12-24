# headless-render-sim-run

Run the simulation from the command line with no window, and print what happened. It is the tool an agent uses most: it answers "did it land, did the wall stop it, where did it end up" without a picture.

- **Feature:** `headless-render` ([doc](../features/headless-render.md))
- **Added:** 2026-12-22
- **Progress:** 2/11 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --ticks 120` prints the state at tick 120 as parseable text, the same on every run, over SSH with no display.

## Steps

- [x] Settle the output's format: RON (the Headless formats row in [decisions](../decisions.md#decisions)).
- [ ] Add `--headless`, `--ticks N` (default 60) and `--help` to `args.rs`. A bad command line prints the usage and exits 2.
- [ ] Add `headless.rs`: init the assets, make the instance, call `sim::step` N times with empty `Actions`, and dump the state.
- [ ] The dump: the scene, the tick, a digest of the state, and for each creature its position, velocity and `is_grounded`. Give its types `Serialize`.
- [ ] Add `--every N`, which dumps each Nth tick, one line each, so a path can be followed.
- [ ] Add `--hold left,up` for simple input held through the run, so no script file is needed for "walk right for a second".
- [x] Keep stdout for the result: the `println!`s in `generate_hills` and `swap_slots_safe` move behind the debug flag or to stderr. The registry dump at start-up is in `app.rs`, which a headless run doesn't reach.
- [ ] Exit 1 with a message, not a panic's backtrace, when the assets or the instance fail.
- [ ] Tests: the default run's exit code and output, two runs equal, and each bad command line exits 2.
- [ ] Mark it built in [the status table](../spec/headless-render.md#status).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs` (new), `game/crates/game/src/main.rs`
- `game/crates/sim/src/digest.rs` (new)
- `game/crates/sim/src/terrain/hills.rs`, `game/crates/sim/src/player/inventory.rs`

## Notes

- 2026-12-23: Inferred: the digest is `Instance::digest` in `sim`, so tests, scenes and replays share it (mirrors `game/crates/sim/src/step.rs`). It hashes `Debug` text, which every type under `Player` derives, with FNV-1a, whose values are published, unlike the standard library's hasher. It is promised only on one source, toolchain and system (mirrors [replays](../spec/debug-tools.md#replays)).
- 2026-12-23: Inferred: `generate_hills` prints to stderr, and a slot swap prints behind the debug flag (mirrors `game/crates/game/src/tooltip.rs`). Behind the flag, the generator's line would never show: the flag is set only while a frame is drawn. So a headless run always has that line on stderr.
- 2026-12-22: after [main-loop-fixed-tick](main-loop-fixed-tick.md), which gives it `sim::step` and `Instance::new`. `Player::new` works. `args.rs` exists since 2026-12-23 ([headless-render](../features/headless-render.md)).
