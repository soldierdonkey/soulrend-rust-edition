# debug-tools-frame-log

Measure the frame time. The tool is built and works in the window. [The first figures](#measured) are in; no target is agreed yet.

- **Feature:** `debug-tools` ([doc](../features/debug-tools.md))
- **Added:** 2026-12-22
- **Progress:** 7/8 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a release run prints its mean, 99th percentile and slowest frame when it ends, and rule 7 says when to run it.

## Steps

- [x] Time each frame of a windowed run, leaving out the first second, and print the mean, the 99th percentile and the slowest at the end.
- [x] Time the parts apart: the ticks, drawing the scene, and drawing the screen.
- [x] Add `--seconds N`, which ends a windowed run by itself, so that with `--script` an agent can measure the same run twice.
- [x] Add `--no-vsync`, through `present_mode` in `game/crates/render/src/window_surface.rs`. Without it, a figure says no more than that the display's rate was kept.
- [x] Check in the running game that `--no-vsync` works on macOS (the owner, by [the list](#to-measure)).
- [x] Remove the commented-out frame-rate text. It went when the game moved to wgpu.
- [ ] Agree a target with the owner, and add the check to rule 7 of [AGENTS.md](../../AGENTS.md). Change the lines in both skills that say there is no such check.
- [x] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## To measure

For the owner. From `game/`, on the machine and display you play on. Plug it in, turn off Low Power Mode, close other heavy apps, and leave the mouse and keyboard alone: each run takes the whole screen for 30 seconds and should close by itself.

```
cargo build --release
./target/release/game --script crates/game/tests/scripts/frame_log.ron --seconds 30 | tail -n 10
./target/release/game --script crates/game/tests/scripts/frame_log.ron --seconds 30 --no-vsync | tail -n 10
```

Run each of the two `game` lines three times and keep all six summaries. Note the Mac's model and the display's refresh rate (System Settings, Displays). What the rows mean is in [the spec](../spec/debug-tools.md#the-frame-log).

- [x] Each run closes by itself and prints the summary once, with `release build` in it.
- [x] With vsync, the mean of `frame` is about 1000 divided by the refresh rate.
- [x] `--no-vsync` works if the mean of `frame` is clearly below that, and `wait` has dropped. If the mean hasn't moved, macOS still holds the pace, or the game can't go faster: `wait` tells which.
- [ ] The three runs of a kind agree. If their 99% differ a lot, something else was busy: run them again.
- [ ] `cargo run --release`, play a little, and end it with the close button; then again with Cmd+Q. Both print the summary once.
- [ ] Hide the window for a few seconds, bring it back and quit. Some frames are "not shown", and the slowest `frame` isn't the time it was away.

To propose a target from the figures: take the worst 99% of the three runs of each kind, and see how much the runs differ. A target closer to today's figure than that would fail by chance.

## Measured

By the owner on 2026-12-24, at `094e00b`: one run of each kind, on an Apple M3, window 2940x1846, release build. In ms:

| Row | Vsync mean | Vsync 99% | Vsync slowest | No vsync mean | No vsync 99% | No vsync slowest |
| --- | --- | --- | --- | --- | --- | --- |
| `frame` | 16.667 | 16.779 | 16.908 | 0.988 | 1.941 | 24.534 |
| `work` | 0.157 | 0.438 | 0.656 | 0.304 | 0.689 | 1.074 |
| `ticks` | 0.003 | 0.009 | 0.016 | 0.001 | 0.012 | 0.033 |
| `scene` | 0.014 | 0.024 | 0.046 | 0.023 | 0.073 | 0.151 |
| `screen` | 0.003 | 0.005 | 0.008 | 0.004 | 0.011 | 0.035 |
| `rest` | 0.138 | 0.402 | 0.602 | 0.276 | 0.633 | 0.991 |
| `wait` | 16.498 | 16.593 | 16.629 | 0.669 | 1.651 | 24.290 |

With vsync: 1740 frames, 0 not shown. Without: 29137 frames, 11 not shown. The slowest frame without vsync was almost all `wait`, so it wasn't the game's own work.

## Decisions

Inferred on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| What the frame time is | Inferred: from one picture being shown to the next, with `work` beside it (mirrors `frame_time` in `game/crates/game/src/app.rs`, from start to start) |
| The rows `rest` and `wait` | Inferred: added to the parts the steps name, which would otherwise look like the whole. No precedent |
| "The screen" | Inferred: a menu, and in play the prompt and the open screen (mirrors the terms in [../README.md](../README.md#terms)) |
| The percentile | Inferred: by nearest rank, the simplest exact definition. No precedent |
| When it prints | Inferred: always, in every build, on stdout (mirrors `assets::print_all` at the start), from `exiting`, after a recording is saved (mirrors `App::save_recording`) |
| `--seconds` | Inferred: counted from the first frame, a whole number, 2 or more, since the first second isn't measured |
| `--seconds` and `--no-vsync` with `--headless`, `--check` or `--list-screens` | Inferred: an error (mirrors `--record` in `Args::check_together`) |
| `--seconds` with `--script` | Inferred: the first end reached closes the window |
| No present mode without vsync | Inferred: the game doesn't start (mirrors `choose_format` in `game/crates/render/src/window_surface.rs`) |

## Open questions

Both block the step on the target. [The first figures](#measured) are in. There is one run of each kind, so how much runs differ isn't known.

1. **What is the target?**
   - A. The tick's limit: the 99% of `frame` without vsync stays under a 60th of a second on the owner's machine. Slower than that, the simulation falls behind. It may be so far from today's figure that a large slowdown passes.
   - B. No worse than now: the 99% of `work` stays within a margin of the figure measured now. It catches a slowdown early, but has to be raised whenever a feature is worth its cost.
   - C. Both: A is never broken, and B is a warning to explain in the commit. **Recommended:** A says what the game needs, and B notices a change while it is small.
   - D. No target: figures are only reported.
2. **Who runs it, and when?** It takes over the owner's screen for 30 seconds.
   - A. An agent asks before each run, after a change to what is ticked or drawn every frame. **Recommended:** the figures come with the change that made them, and the screen isn't taken by surprise.
   - B. The owner runs it, from the list of things to check in the running game.
   - C. Agents run it freely.

## Files

- `game/crates/game/src/frame_log.rs` (new)
- `game/crates/game/src/app.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/args.rs`
- `game/crates/render/src/window_surface.rs`
- `game/crates/game/src/frame.rs`, `game/crates/render/src/gpu.rs`
- `game/crates/game/tests/scripts/frame_log.ron`
- `AGENTS.md`, `.claude/skills/`

## Notes

- 2026-12-24: what is left needs the owner: the target, and three checks of the list above. The skills' lines about the check now say that the times are printed and that no target is agreed; they change again with the target, and [AGENTS.md](../../AGENTS.md) then too.
- 2026-12-22: a headless PNG's time isn't a frame rate. This needs a window on a real display.
