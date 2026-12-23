# headless-render-frame

Save what a player would see at a tick as a PNG, so an agent can look at a change it drew.

- **Feature:** `headless-render` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 2/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --test-scene wall --ticks 60 --out target/headless/wall.png` writes a 1920x1080 PNG, and an agent that reads it sees the scene.

## Steps

- [x] Settle how the frame is made: offscreen by wgpu, with no window (the Headless frame row in [decisions](../decisions.md#decisions)).
- [x] Move the canvas (making it, and drawing one frame of a state on it) out of `main` into one function that the loop and the headless run both call: `new_canvas` and `draw_frame` in `game/crates/game/src/frame.rs`. `Gpu::read` gives the pixels.
- [ ] With `--out`, open the graphics device with `Gpu::headless`, run the ticks, draw the last state with `draw_frame`, read it with `Gpu::read`, and save it as a PNG. The `png` crate, which `render` has for decoding, also encodes. Create the folders. Without `--out` no graphics device opens. No window opens either way.
- [ ] Add `--camera X,Y`, in blocks, to look somewhere other than at the player.
- [ ] Report a file that can't be written: exit 1 with a message that names it.
- [ ] With no graphics driver, exit 1 with `GpuError`'s message, which says so.
- [ ] A test that writes a PNG and checks its size and that it isn't one colour. Like the tests in `game/crates/game/src/frame/tests.rs`, it needs a GPU or a software driver but no window, so it isn't `#[ignore]`d.
- [ ] By hand: compare the PNG with the running game.
- [ ] Mark it built in [the status table](../spec/headless-render.md#status), and add it to rule 7 of [AGENTS.md](../../AGENTS.md).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/args.rs`
- `game/crates/game/src/frame.rs`, `game/crates/render/src/pixels.rs`

## Notes

- 2026-12-23: the steps are rewritten for wgpu. `draw_frame` also moves the player, by the frame time it is given, until [main-loop-fixed-tick](main-loop-fixed-tick.md) splits the two. The sprites are made by `sprites::init`, which needs a `Painter`; `graphics` in `game/crates/game/src/frame/tests.rs` shows the order.
- 2026-12-23: until this is built, a test can draw a frame and check its pixels: `frame` in the same file.
- 2026-12-22: the restructure compared frames in a scratch copy, saved from a small macroquad window. Two builds gave identical bytes.
- 2026-12-22: after [headless-render-sim-run](headless-render-sim-run.md) and [rendering-wgpu](rendering-wgpu.md).
