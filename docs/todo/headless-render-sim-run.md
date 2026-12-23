# headless-render-sim-run

Run the simulation from the command line with no window, and print what happened. It is the tool an agent uses most: it answers "did it land, did the wall stop it, where did it end up" without a picture.

- **Feature:** `headless-render` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 0/11 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --ticks 120` prints the state at tick 120 as parseable text, the same on every run, over SSH with no display.

## Open questions

- The output's format: [Q3](../decisions.md#q3-what-format-do-headless-runs-read-and-write). Blocks the dump.

## Steps

- [ ] Settle [Q3](../decisions.md#q3-what-format-do-headless-runs-read-and-write) with `/resolve`.
- [ ] Add `--headless`, `--ticks N` (default 60) and `--help` to `args.rs`. A bad command line prints the usage and exits 2.
- [ ] Add `headless.rs`: init the assets, make the instance, call `sim::step` N times with empty `Actions`, and dump the state.
- [ ] The dump: the scene, the tick, a digest of the state, and for each creature its position, velocity and `is_grounded`. Give its types `Serialize`.
- [ ] Add `--every N`, which dumps each Nth tick, one line each, so a path can be followed.
- [ ] Add `--hold left,up` for simple input held through the run, so no script file is needed for "walk right for a second".
- [ ] Keep stdout for the result: the registry dump at start-up and the `println!`s in `generate_hills` and `swap_slots_safe` move behind the debug flag or to stderr.
- [ ] Exit 1 with a message, not a panic's backtrace, when the assets or the instance fail.
- [ ] Tests: the default run's exit code and output, two runs equal, and each bad command line exits 2.
- [ ] Mark it built in [the status table](../spec/headless-render.md#status), and create the feature doc.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `crates/game/src/args.rs`, `crates/game/src/headless.rs` (new), `crates/game/src/main.rs`
- `crates/sim/src/terrain/hills.rs`, `crates/sim/src/player/inventory.rs`

## Notes

- 2026-12-22: after [main-loop-fixed-tick](main-loop-fixed-tick.md), which gives it `sim::step`, and step 2 of [kinematics-rework](kinematics-rework.md), without which `Player::new` panics. `args.rs` comes from [data-asset-check](data-asset-check.md).
