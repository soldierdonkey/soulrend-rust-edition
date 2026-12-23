# debug-tools-frame-log

Measure the frame time. There is no figure at all today: the frame-rate text in `main.rs` is commented out.

- **Feature:** `debug-tools` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 0/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a release run prints its mean, 99th percentile and slowest frame when it ends, and rule 7 says when to run it.

## Steps

- [ ] Time each frame of a windowed run, leaving out the first second, and print the mean, the 99th percentile and the slowest at the end.
- [ ] Time the parts apart: the ticks, drawing the scene, and drawing the screen.
- [ ] Add `--seconds N`, which ends a windowed run by itself, so that with `--script` an agent can measure the same run twice.
- [ ] Add `--no-vsync`, through `present_mode` in `game/crates/render/src/window_surface.rs`, and check that it works on macOS. Without it, a figure says no more than that the display's rate was kept.
- [ ] Remove the commented-out frame-rate text from `main.rs`, or put it in the overlay.
- [ ] Agree a target with the owner, and add the check to rule 7 of [AGENTS.md](../../AGENTS.md). Change the lines in both skills that say there is no such check.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/frame_log.rs` (new)
- `game/crates/game/src/main.rs`, `game/crates/game/src/config.rs`, `game/crates/game/src/args.rs`
- `game/crates/render/src/window_surface.rs`
- `AGENTS.md`, `.claude/skills/`

## Notes

- 2026-12-22: a headless PNG's time isn't a frame rate. This needs a window on a real display.
