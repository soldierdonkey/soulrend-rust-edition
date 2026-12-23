# debug-tools-replays

Record the `Actions` of a run and play them back exactly. The owner can record a bug and hand the file to an agent, and an agent can write a script to test a jump.

- **Feature:** `debug-tools` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 0/9 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a run recorded in a window ends in the same state digest when it is played back headless.

## Open questions

- The file's format: [Q3](../decisions.md#q3-what-format-do-headless-runs-read-and-write). Blocks every other step.

## Steps

- [ ] Settle [Q3](../decisions.md#q3-what-format-do-headless-runs-read-and-write) with `/resolve`, if it is still open.
- [ ] Add `Replay`: a version, the build, the scene, the tick count, and `Actions` at each tick where they change. Give `Actions` and `Direction` `Serialize`.
- [ ] `--record PATH` writes one when a windowed run ends, by Escape or by closing the window.
- [ ] `--script PATH` plays one, headless or in a window, ignoring live input. A run ends at `--ticks` or the script's end, whichever is later.
- [ ] Refuse another version, and warn about another build. A script written by hand may leave the build out.
- [ ] Record the slot swaps too, or refuse to record while a screen is open. Say which in [the spec](../spec/debug-tools.md#replays).
- [ ] Tests: a recorded run and its replay end the same, and a hand-written script jumps the `gap` scene.
- [ ] Document the format in the spec, with a short example an agent can copy, and mark it built.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `crates/game/src/replay.rs` (new)
- `crates/sim/src/player/actions.rs`, `crates/sim/src/helper/direction.rs`
- `crates/game/src/args.rs`, `crates/game/src/headless.rs`, `crates/game/src/main.rs`

## Notes

- 2026-12-22: after [debug-tools-test-scenes](debug-tools-test-scenes.md).
