# headless-render-frame

Save what a player would see at a tick as a PNG, so an agent can look at a change it drew.

- **Feature:** `headless-render` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 2/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --test-scene wall --ticks 60 --out target/headless/wall.png` writes a 1920x1080 PNG, and an agent that reads it sees the scene.

## Steps

- [x] Settle how the frame is made: offscreen by wgpu, with no window (the Headless frame row in [decisions](../decisions.md#decisions)). **The steps below still assume a small macroquad window. Rewrite them before starting.**
- [x] Move the canvas (making it, and drawing one frame of a state on it) out of `main` into one function that the loop and the headless run both call: `new_canvas` and `draw_frame` in `game/crates/game/src/frame.rs`. `Gpu::read` gives the pixels.
- [ ] With `--out`, open a small window that isn't fullscreen, run the ticks, draw one frame on the canvas, save it with `get_texture_data().export_png`, and exit. Create the folders. Without `--out` no window opens, as before.
- [ ] Add `--camera X,Y`, in blocks, to look somewhere other than at the player.
- [ ] Report a file that can't be written: `export_png` returns nothing and panics on an error.
- [ ] With no display, exit 1 with a message that says so, if miniquad lets us find out before it aborts.
- [ ] A test that writes a PNG and checks its size and that it isn't one colour. It is `#[ignore]`d by default, since it opens a window.
- [ ] By hand: compare the PNG with the running game.
- [ ] Mark it built in [the status table](../spec/headless-render.md#status), and add it to rule 7 of [AGENTS.md](../../AGENTS.md).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/headless.rs`, `game/crates/game/src/main.rs`, `game/crates/game/src/args.rs`
- `game/crates/render/src/canvas.rs` (new)

## Notes

- 2026-12-22: the restructure's before-and-after check did this in a scratch copy, with macroquad 0.4.14 on macOS: a 320x180 window, `render_target.texture.get_texture_data().export_png(path)` after `set_default_camera()`, then `std::process::exit(0)`. The PNGs were 1920x1080 and the right way up, and two builds gave identical bytes.
- 2026-12-22: after [headless-render-sim-run](headless-render-sim-run.md) and [rendering-wgpu](rendering-wgpu.md).
