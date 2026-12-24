# headless-render-frame

Save what a player would see at a tick as a PNG, so an agent can look at a change it drew.

- **Feature:** `headless-render` ([doc](../features/headless-render.md))
- **Added:** 2026-12-22
- **Progress:** 9/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --test-scene wall --ticks 60 --out target/headless/wall.png` writes a 1920x1080 PNG, and an agent that reads it sees the scene.

## Steps

- [x] Settle how the frame is made: offscreen by wgpu, with no window (the Headless frame row in [decisions](../decisions.md#decisions)).
- [x] Move the canvas (making it, and drawing one frame of a state on it) out of `main` into one function that the loop and the headless run both call: `new_canvas` and `draw_frame` in `game/crates/game/src/frame.rs`. `Gpu::read` gives the pixels.
- [x] With `--out`, open the graphics device with `Gpu::headless`, run the ticks, draw the last state with `draw_frame`, read it with `Gpu::read`, and save it as a PNG. The `png` crate, which `render` has for decoding, also encodes. Create the folders. Without `--out` no graphics device opens. No window opens either way.
- [x] Add `--camera X,Y`, in blocks, to look somewhere other than at the player.
- [x] Report a file that can't be written: exit 1 with a message that names it.
- [x] With no graphics driver, exit 1 with `GpuError`'s message, which says so.
- [x] A test that writes a PNG and checks its size and that it isn't one colour. Like the tests in `game/crates/game/src/frame/tests.rs`, it needs a GPU or a software driver but no window, so it isn't `#[ignore]`d.
- [ ] By hand: compare the PNG with the running game.
- [x] Mark it built in [the status table](../spec/headless-render.md#status), and add it to rule 7 of [AGENTS.md](../../AGENTS.md).
- [x] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/args.rs`
- `game/crates/game/src/frame.rs`, `game/crates/render/src/pixels.rs`
- `game/crates/game/src/state.rs`, `game/crates/game/src/in_game.rs`
- `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-23: only the comparison with the running game is left. It is for the owner, from `game/`:
  - `cargo run -- --headless --ticks 60 --out target/headless/new-instance.png`, then `cargo run`, make an instance and touch nothing. The ground, the player's place and pose, and the red prompt are the same in both.
  - `cargo run -- --headless --test-scene wall --ticks 60 --out target/headless/wall.png`, then `cargo run -- --test-scene wall`. The same, with the wall to the right.
  - On a wide-gamut screen the window's colours are more vivid than the picture's. That is settled (Window colours on macOS in [decisions](../decisions.md#decisions)).
- 2026-12-23: Inferred: `--camera` needs `--out`, and is the middle of the view, clamped to the map (mirrors `draw_scene`).
- 2026-12-23: Inferred: the camera is a field of `InGameState`, so `draw_frame` keeps its signature (mirrors `InGameState::previous`, which is also only for drawing).
- 2026-12-23: Inferred: `--out` needs `--headless` (mirrors `--ticks` in `game/crates/game/src/args.rs`).
- 2026-12-23: Inferred: the picture includes the red prompt (mirrors `draw_frame`: it is what a player would see).
- 2026-12-23: Inferred: the graphics device opens before the simulation runs, and the dump is printed even if the PNG can't be written (mirrors the order in the third step, and the dump is right either way).
- 2026-12-23: Inferred: the file is a PNG whatever its name ends in, and replaces one that is there. No precedent; the simplest rule.
- 2026-12-23: the steps are rewritten for wgpu. `draw_frame` also runs the ticks due in the frame time it is given; at 0 it runs none, and with a new `InGameState` it draws the instance exactly as it is. The sprites are made by `sprites::init`, which needs a `Painter`; `graphics` in `game/crates/game/src/frame/tests.rs` shows the order.
- 2026-12-22: the restructure compared frames in a scratch copy, saved from a small macroquad window. Two builds gave identical bytes.
- 2026-12-22: after `headless-render-sim-run` and `rendering-wgpu` (both done).
