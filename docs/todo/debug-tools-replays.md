# debug-tools-replays

Record the `Actions` of a run and play them back exactly. The owner can record a bug and hand the file to an agent, and an agent can write a script to test a jump.

- **Feature:** `debug-tools` ([doc](../features/debug-tools.md))
- **Added:** 2026-12-22
- **Progress:** 9/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a run recorded in a window ends in the same state digest when it is played back headless.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| A second instance in one `--record` run | The last instance played replaces the file |
| A field left out of `actions`, or of an input | Inferred: it isn't asked for. An unknown field is an error (mirrors [data-params-file](data-params-file.md): "missing or misspelt is an error") |
| Presses | Inferred: `jump` and `dash` count for their own tick only (mirrors `Actions::clear_presses`) |
| No `scene` | Inferred: a new instance, as the menus make (mirrors `Instance::new`) |
| The build | Inferred: a hash of what decides a run, made by `game/crates/game/build.rs`, as the version is always 0.1.0 and a git commit misses edits (mirrors what [the digest](../spec/headless-render.md#the-digest) promises) |
| Escape while a script plays | Inferred: it leaves for the instance manager, as in any instance, and the script is dropped (mirrors `game/crates/game/src/frame.rs`) |
| A `digest` in the file | Inferred: a recording has the digest it ended in, and another end is a warning with exit code 0, since the run finished (mirrors [exit codes](../spec/headless-render.md#exit-codes)) |
| `--record` with `--headless` or `--script` | Inferred: a bad command line. Only what is played in the window is recorded (mirrors the step below: "when a windowed run ends") |
| Slot swaps | Inferred: recorded, not refused, so a run can be recorded with a screen open. A click on a slot does nothing while a script plays (mirrors `Playback` in place of the keyboard) |
| A panic | Inferred: it still saves the recording, since the file is for bugs (mirrors `catch_unwind` in `App::resumed`) |
| `--script` with `--hold` or `--test-scene` | Inferred: a bad command line, since the script has its own input and scene (mirrors `Args::check_together`) |
| A script that can't be read | Inferred: exit code 1 (mirrors [exit codes](../spec/headless-render.md#exit-codes): a file failed) |

## Steps

- [x] Settle the file's format: RON (the Headless formats row in [decisions](../decisions.md#decisions)).
- [x] Add `Replay`: a version, the build, the scene, the tick count, and `Actions` at each tick where they change. Give `Actions` and `Direction` `Serialize`.
- [x] `--record PATH` writes one when a windowed run ends, by Escape or by closing the window.
- [x] `--script PATH` plays one, headless or in a window, ignoring live input. A run ends at `--ticks` or the script's end, whichever is later.
- [x] Refuse another version, and warn about another build. A script written by hand may leave the build out.
- [x] Record the slot swaps too, or refuse to record while a screen is open. Say which in [the spec](../spec/debug-tools.md#replays).
- [x] Tests: a recorded run and its replay end the same, and a hand-written script jumps the `gap` scene.
- [x] Document the format in the spec, with a short example an agent can copy, and mark it built.
- [x] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.
- [ ] Checked by the owner in the running game ([the list](#to-check-in-the-running-game)). An agent can't open the window, and the todo is done when a run recorded in it plays back to the same digest.

## To check in the running game

From `game/`. The first two are the todo's done-when. The game opens fullscreen.

- [ ] `cargo run -- --record target/replays/a.ron`. Make an instance, walk, jump, tap W quickly, press R, then press Escape. The terminal says `Recorded … ticks to 'target/replays/a.ron'.`, and the game is still open. Close it.
- [ ] `cargo run -- --headless --script target/replays/a.ron`. It prints the same `digest` as the one at the end of the file, and there is no `Replay Warning`.
- [ ] `cargo run -- --script target/replays/a.ron`. The same run plays, W, A, S, D and R do nothing, and the window closes at the end with no warning.
- [ ] The same, with Escape halfway. The instance manager shows, and a new instance can be made and played with the keys.
- [ ] `cargo run -- --record target/replays/b.ron --test-scene gap`. Walk, leave fullscreen and use the close button. The terminal says `Recorded`. Play it with `--headless --script`: no warning.
- [ ] The same, ending with Cmd+Q in place of the close button.
- [ ] `cargo run -- --record target/replays/c.ron`. Play two instances, one after the other, and then `cargo run -- --script target/replays/c.ron`. It is the second one.
- [ ] `cargo run -- --script crates/game/tests/scripts/jump_the_gap.ron`. The player runs, jumps the gap and stops, and the window closes.

## Files

- `game/crates/game/src/replay.rs`, `game/crates/game/build.rs`, `game/crates/game/tests/scripts/jump_the_gap.ron`
- `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/helper/direction.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/app.rs`
- `game/crates/game/src/runtime.rs`, `game/crates/game/src/state.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/frame.rs`
- `game/crates/game/src/menu/screen.rs`, `game/crates/data/src/ui.rs`, `game/crates/data/src/items/armor.rs`

## Notes

- 2026-12-23: only the check in the running game is left. Three recordings, made by a test through the calls the window makes, were played by the program with `--headless --script`, and ended in the same digests.
- 2026-12-23: a later option that changes what a run does, such as `--data`, has to be in the replay or be refused with `--record`, since the build doesn't cover it.
- 2026-12-22: after `debug-tools-test-scenes` (done, [debug-tools](../features/debug-tools.md)).
