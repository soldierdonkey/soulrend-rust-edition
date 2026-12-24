# debug-tools-replays

Record the `Actions` of a run and play them back exactly. The owner can record a bug and hand the file to an agent, and an agent can write a script to test a jump.

- **Feature:** `debug-tools` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 1/9 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a run recorded in a window ends in the same state digest when it is played back headless.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| A second instance in one `--record` run | The last instance played replaces the file |

## Steps

- [x] Settle the file's format: RON (the Headless formats row in [decisions](../decisions.md#decisions)).
- [ ] Add `Replay`: a version, the build, the scene, the tick count, and `Actions` at each tick where they change. Give `Actions` and `Direction` `Serialize`.
- [ ] `--record PATH` writes one when a windowed run ends, by Escape or by closing the window.
- [ ] `--script PATH` plays one, headless or in a window, ignoring live input. A run ends at `--ticks` or the script's end, whichever is later.
- [ ] Refuse another version, and warn about another build. A script written by hand may leave the build out.
- [ ] Record the slot swaps too, or refuse to record while a screen is open. Say which in [the spec](../spec/debug-tools.md#replays).
- [ ] Tests: a recorded run and its replay end the same, and a hand-written script jumps the `gap` scene.
- [ ] Document the format in the spec, with a short example an agent can copy, and mark it built.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/replay.rs` (new)
- `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/helper/direction.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/app.rs`

## Notes

- 2026-12-22: after [debug-tools-test-scenes](debug-tools-test-scenes.md).
