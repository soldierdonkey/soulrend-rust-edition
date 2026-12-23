# rendering-wgpu

Replace macroquad with wgpu for drawing and winit for the window and input. A frame can then be drawn with no window, by the same code the player sees. What the player sees and does stays the same.

- **Feature:** `rendering` ([doc](../features/rendering.md)), with `main-loop` and `menus`
- **Added:** 2026-12-22
- **Progress:** 0/14 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** nothing in the workspace depends on macroquad, the game looks and plays as before, and a test draws the canvas with no window.

## Decisions

The choices are the Engine, 2D drawing, Window and input, Text and Rewrite order rows in [decisions](../decisions.md#decisions), with details in [rendering](../spec/rendering.md#the-wgpu-rewrite-planned) and [main-loop](../spec/main-loop.md#window-and-input-planned). The rows below were proposed when this was written. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Order of work | The new code is built and tested beside macroquad, then one commit switches the game over. `master` runs after every commit |
| Drawing calls | Drawing functions take the 2D layer as an argument (`draw_scene(canvas, …)`). There is no global drawing context |
| Shared types | `sim::rect::Rect`, `glam` directly, and our own `Color` in `render` |
| Colour | Textures and the canvas use non-sRGB formats, so blending gives the numbers macroquad's does |
| Batching | One draw call per run of quads with the same texture. No atlas, except for letters, until a measurement asks for one |
| winit version | The newest stable release (0.30.13 on 2026-12-22), not the 0.31 beta |

## Open questions

- **What font do the buttons and the instance screens use?** They draw with macroquad's built-in font (`draw_text`, and `measure_text(…, None, …)`), which goes with it. Recommended: the game's own font, `game/assets/config/font.ttf`, as tooltips use. It is the one visible change. The other way is to add macroquad's font file to `game/assets/`, which keeps the look and needs its licence checked. Blocks the switch.

## Steps

- [ ] Keep "before" frames to compare with: the main menu, both instance screens, and play at a few positions. Take them in a scratch copy, as the restructure did ([headless-render-frame](headless-render-frame.md#notes)). Take the inventory and a tooltip too: no key opens them in game, so the copy has to call `render_screen`, with `test:iron_axe` repaired.
- [ ] Move all input into `Inputs`: the mouse position, the left button down and released, and the keys held and just pressed. Everything else reads `Inputs`, not macroquad: `controls.rs`, `main.rs`, the instance screens and the widgets. It is still filled from macroquad for now. This is also the first step of [headless-render-screens](headless-render-screens.md); tick it there.
- [ ] Replace macroquad's `Rect` and `Color` with the shared types. `sim`'s `Rect` needs a `contains` that treats edges as macroquad's does, with a test.
- [ ] Add wgpu to `render`: `Gpu`, holding the device and queue, made with or without a window's surface. When there is no graphics adapter it returns an error that says so.
- [ ] Add the 2D layer: `Canvas`, with `sprite` (a size, and a rotation about a pivot), `rect` and `line`. It draws in call order onto a texture it is handed, with nearest filtering and alpha blending.
- [ ] Read a texture back into pixels. Test the layer with it and no window: a sprite's pixels, a quarter turn, a line's thickness, one thing drawn over another, and a half-transparent one. On a machine with no adapter these tests fail with a clear message; they don't pass silently.
- [ ] Load sprites without macroquad: decode each PNG to RGBA (`game/assets/` has RGB and palette ones too) and make wgpu textures. Bake modular sprites from the decoded images, not from textures read back.
- [ ] Draw text: fontdue makes each letter once per size, into an atlas, and the 2D layer draws it. Add `measure_text` with macroquad's meaning for `width`, `height` and `offset_y`, since layout depends on them. Test the measurements.
- [ ] Switch over, in one commit. A winit application opens the borderless fullscreen window and runs the frame; the canvas is drawn and then scaled to the window with black bars. Every drawing function takes the `Canvas`. Handle a resize, a lost surface, the close button, vsync, and keys left held when the window loses focus.
- [ ] Remove macroquad from `game/Cargo.toml`, with the note there that ties `glam` to it, and `#[macroquad::main]`. `main` is now a plain function.
- [ ] Make `game/scripts/check-crate-graph.sh` forbid wgpu and winit in `data` and `sim`, and check that it catches one added on purpose. Drop macroquad and miniquad from it.
- [ ] Compare "after" frames with the "before" ones, and explain every difference. Letters may differ slightly: macroquad makes them at the display's pixel density, and the new code at the canvas's.
- [ ] Checked in the running game, on the owner's display: menus, clicks, walking, resizing, and leaving and returning to the window.
- [ ] Update the docs. The specs [rendering](../spec/rendering.md), [main-loop](../spec/main-loop.md), [architecture](../spec/architecture.md) and [headless-render](../spec/headless-render.md) describe wgpu as built, and the Engine row in [decisions](../decisions.md#decisions) drops macroquad. Grep for `macroquad` and `miniquad` in the docs, the open todos, `README.md` and `AGENTS.md`. Then the feature docs and their Files sections, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/Cargo.toml`, `game/crates/render/Cargo.toml`, `game/crates/game/Cargo.toml`
- `game/crates/render/src/gpu.rs`, `game/crates/render/src/canvas.rs`, `game/crates/render/src/canvas.wgsl`, `game/crates/render/src/text.rs`, `game/crates/render/src/color.rs` (new)
- `game/crates/render/src/`: every file there today draws with macroquad
- `game/crates/sim/src/rect.rs`
- `game/crates/game/src/main.rs`, `game/crates/game/src/config.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/controls.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/tooltip.rs`, `game/crates/game/src/menu/`
- `game/scripts/check-crate-graph.sh`

## Notes

- 2026-12-22: after part 1 of [kinematics-rework](kinematics-rework.md), so that play can be compared before and after. Part 2 of it comes after this.
- 2026-12-22: `render` and `game` are about 1,500 lines together. They draw only textured quads (some turned by quarters), one kind of solid rectangle, horizontal lines and text.
- 2026-12-22: [headless-render-frame](headless-render-frame.md) saves PNGs from the command line. This todo only makes that possible, with the canvas function and the read-back.
