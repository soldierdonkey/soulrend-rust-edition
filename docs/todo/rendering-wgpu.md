# rendering-wgpu

Replace macroquad with wgpu for drawing and winit for the window and input. A frame can then be drawn with no window, by the same code the player sees. What the player sees and does stays the same.

- **Feature:** `rendering` ([doc](../features/rendering.md)), with `main-loop` and `menus`
- **Added:** 2026-12-22
- **Progress:** 14/15 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** nothing in the workspace depends on macroquad, the game looks and plays as before, and a test draws the canvas with no window.

## Decisions

The choices are the Engine, 2D drawing, Window and input, Text and Rewrite order rows in [decisions](../decisions.md#decisions), with details in [rendering](../spec/rendering.md#the-graphics-device) and [main-loop](../spec/main-loop.md#window-and-input). The rows below were proposed when this was written. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Order of work | The new code is built and tested beside macroquad, then one commit switches the game over. `master` runs after every commit |
| Drawing calls | Drawing functions take the 2D layer as an argument (`draw_scene(canvas, …)`). There is no global drawing context |
| Shared types | `sim::rect::Rect`, `glam` directly, and our own `Color` in `render` |
| Colour | Textures and the canvas use non-sRGB formats, so blending gives the numbers macroquad's does |
| Batching | One draw call per run of quads with the same texture. No atlas, except for letters, until a measurement asks for one |
| Font | The game's own font for all text, already in place ([rendering](../spec/rendering.md#the-font)). There is no fallback to macroquad's built-in font |
| winit version | The newest stable release (0.30.13 on 2026-12-22), not the 0.31 beta |
| Window resolution | The window is drawn at the display's physical pixels, so on a Retina display it is sharper than macroquad's (2026-12-23) |
| Tooltip position | Rounded to whole pixels, in its own commit after the "after" frames are compared (2026-12-23) |
| Graphics backends | Metal on macOS, Vulkan, and DirectX 12 on Windows (2026-12-23) |

## Open questions

- **On a Mac, should the window's colours stay as vivid as they were, or be converted to standard (sRGB) colours?** Blocks nothing. macroquad's window most likely wasn't colour-managed (not measured), so a wide-gamut screen, such as a MacBook's, shows colours more vivid than an image viewer does.
  1. As they were (recommended, and built): the game looks as before. Colours vary a little between displays.
  2. Standard colours: the same on every Mac, and as in a saved PNG, but slightly duller than before on such a screen. To choose it, use `SurfaceColorSpace::Auto` on every system for `color_space` in `game/crates/render/src/window_surface.rs`.
- **`README.md` says "Licensed under the terms in LICENSE", but that file (GPL 3) was deleted in 15c87ae, "removed old files". What should change?** Blocks nothing; until it's settled, the link is broken.
  1. Restore the file (recommended, since the README still relies on it): `git checkout 15c87ae^ -- LICENSE`, and list it in the [feature map](../feature-map.md) again.
  2. Take the sentence out of `README.md`. The repo then states no licence.

## Steps

- [x] Keep "before" frames to compare with: the main menu, both instance screens, and play at a few positions. Take them in a scratch copy, as the restructure did ([headless-render-frame](headless-render-frame.md#notes)). Take the inventory and a tooltip too: no key opens them in game, so the copy has to call `render_screen`, with `test:iron_axe` repaired.
- [x] Move all input into `Inputs`: the mouse position, the left button down and released, and the keys held and just pressed. Everything else reads `Inputs`, not macroquad: `controls.rs`, `main.rs`, the instance screens and the widgets. It is still filled from macroquad for now. This is also the first step of [headless-render-screens](headless-render-screens.md); tick it there.
- [x] Replace macroquad's `Rect` and `Color` with the shared types. `sim`'s `Rect` needs a `contains` that treats edges as macroquad's does, with a test.
- [x] Add wgpu to `render`: `Gpu`, holding the device and queue, made with or without a window's surface. When there is no graphics adapter it returns an error that says so.
- [x] Add the 2D layer: `Canvas`, with `sprite` (a size, and a rotation about a pivot), `rect` and `line`. It draws in call order onto a texture it is handed, with nearest filtering and alpha blending.
- [x] Read a texture back into pixels. Test the layer with it and no window: a sprite's pixels, a quarter turn, a line's thickness, one thing drawn over another, and a half-transparent one. On a machine with no adapter these tests fail with a clear message; they don't pass silently.
- [x] Load sprites without macroquad: decode each PNG to RGBA (`game/assets/` has RGB and palette ones too) and make wgpu textures. Bake modular sprites from the decoded images, not from textures read back.
- [x] Draw text: fontdue makes each letter once per size, into an atlas, and the 2D layer draws it. Add `measure_text` with macroquad's meaning for `width`, `height` and `offset_y`, since layout depends on them. Test the measurements.
- [x] Switch over, in one commit. A winit application opens the borderless fullscreen window and runs the frame; the canvas is drawn and then scaled to the window with black bars. Every drawing function takes the `Canvas`. Handle a resize, a lost surface, the close button, vsync, and keys left held when the window loses focus.
- [x] Remove macroquad from `game/Cargo.toml`, with the note there that ties `glam` to it, and `#[macroquad::main]`. `main` is now a plain function.
- [x] Make `game/scripts/check-crate-graph.sh` forbid wgpu and winit in `data` and `sim`, and check that it catches one added on purpose. Drop macroquad and miniquad from it.
- [x] Compare "after" frames with the "before" ones, and explain every difference. Letters may differ slightly: macroquad makes them at the display's pixel density, and the new code at the canvas's.
- [x] Round the tooltip's position to whole pixels, so that its letters stay even at half-pixel mouse positions. Test it with no window.
- [ ] Checked in the running game, on the owner's display: menus, clicks, walking, resizing, and leaving and returning to the window.
- [x] Update the docs. The specs [rendering](../spec/rendering.md), [main-loop](../spec/main-loop.md), [architecture](../spec/architecture.md) and [headless-render](../spec/headless-render.md) describe wgpu as built, and the Engine row in [decisions](../decisions.md#decisions) drops macroquad. Grep for `macroquad` and `miniquad` in the docs, the open todos, `README.md` and `AGENTS.md`. Then the feature docs and their Files sections, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/Cargo.toml`, `game/crates/render/Cargo.toml`, `game/crates/game/Cargo.toml`
- `game/crates/render/src/gpu.rs`, `game/crates/render/src/canvas.rs`, `game/crates/render/src/canvas.wgsl`, `game/crates/render/src/painter.rs`, `game/crates/render/src/pixels.rs`, `game/crates/render/src/font.rs`, `game/crates/render/src/letters.rs`, `game/crates/render/src/color.rs`, `game/crates/render/src/window_surface.rs`, `game/crates/game/src/app.rs`, `game/crates/game/src/frame.rs`, `game/crates/game/src/input_state.rs` (new)
- `game/crates/render/src/color/tests.rs`, `game/crates/render/src/gpu/tests.rs`, `game/crates/render/src/canvas/tests.rs`, `game/crates/render/src/pixels/tests.rs`, `game/crates/render/src/sprites/tests.rs`, `game/crates/render/src/font/tests.rs`, `game/crates/render/src/letters/tests.rs`, `game/crates/render/src/window_surface/tests.rs`, `game/crates/render/src/threepatch/tests.rs`, `game/crates/render/src/rich_text/tests.rs`, `game/crates/game/src/app/tests.rs`, `game/crates/game/src/frame/tests.rs`, `game/crates/game/src/input_state/tests.rs`, `game/crates/sim/src/rect/tests.rs` (new)
- `game/crates/render/src/`: the files that drew with macroquad
- `game/crates/sim/src/rect.rs`
- `game/crates/game/src/main.rs`, `game/crates/game/src/config.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/controls.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/tooltip.rs`, `game/crates/game/src/menu/`
- `game/scripts/check-crate-graph.sh`

## Notes

- 2026-12-22: after part 1 of [kinematics-rework](kinematics-rework.md), so that play can be compared before and after. Part 2 of it comes after this.
- 2026-12-22: `render` and `game` are about 1,500 lines together. They draw only textured quads (some turned by quarters), one kind of solid rectangle, horizontal lines and text.
- 2026-12-22: [headless-render-frame](headless-render-frame.md) saves PNGs from the command line. This todo only makes that possible, with the canvas function and the read-back.
- 2026-12-22: the "before" frames are 13 PNGs of the canvas, from a patched copy of 4997b92 that is not in the repo. To make them again: a 320x180 window; a frame time of 0; the mouse position set in `INPUT` and its buttons ignored; the state rebuilt every frame as `instance_creator` builds it; five frames drawn before the one saved; and `get_texture_data().export_png` after `set_default_camera()`. Two runs gave identical bytes. macroquad's `dpi_scale` was 1, and no letter had a soft edge.
- 2026-12-22: the frames, with places in blocks (the player's top-left corner) and the mouse at 10,10 unless given: the main menu; the same with the mouse at 960,840; the instance manager; the instance creator; play at 4,10, at 50.3,11, at 62.41,8.63, at 99.5,11.4, at 0,0 and at 99.5,49; the inventory over play at 4,10; the same with the mouse at 400,210, for the tooltip; and the inventory with a baked sprite in the first hotbar slot.
- 2026-12-22: in the copy only, `test:iron_axe` got the `sprite` its `Weapon` lacks ([data-asset-check](data-asset-check.md) fixes the real one), and a `test:baked_axe` item was added, with one layer (base `test:iron_axe`, palette `soulrend:crimson`), since no asset uses a modular sprite.
- 2026-12-22: macroquad smooths baked sprites, because `sprites::bake` sets no filter. The new code draws them with nearest filtering, so that frame will differ. It is the only frame with alpha below 255 (lowest 191, at the sprite's smoothed edges).
- 2026-12-22: macroquad turns a `Color` into bytes by truncating (`(c * 255.) as u8`), so `RED` is drawn as 229, 40, 56. Our `Color` has to do the same, or solid colours and text can be off by one.
- Inferred: also keep frames of the play button hovered and of a baked sprite, to cover steps 3 and 7 (mirrors `game/crates/game/src/menu/widget.rs`, `game/crates/render/src/sprites.rs`).
- Inferred: `main` makes one `Inputs` per frame and passes it as `&Inputs`; there is no `INPUT` static any more (mirrors the Drawing calls row above).
- Inferred: keys are our own `Key` enum, with only the eight keys in use, named by physical place (mirrors `game/crates/sim/src/helper/direction.rs`). Held and pressed keys are `HashSet`s, as in macroquad.
- Inferred: `Inputs` stays in `runtime.rs`, with tests in `runtime/tests.rs` and `controls/tests.rs` (mirrors `game/crates/sim/src/player/tests.rs`).
- Inferred: `letterbox` in `runtime.rs` places the canvas in the window for both the mouse and the drawing, which were the same sum twice. The window's size isn't in `Inputs`, since only `letterbox` uses it.
- Inferred: the colour constants are free constants in `render::color` (`RED`, not `Color::RED`), so call sites keep macroquad's names (mirrors `game/crates/data/src/consts.rs`). Only the five in use exist (mirrors `Key` in `game/crates/game/src/runtime.rs`).
- Inferred: `hex_to_color` stays a function in its own file, now returning our `Color` (mirrors `game/crates/render/src/hex_to_color.rs` before the change).
- Inferred: tests are in `rect/tests.rs` and `color/tests.rs`, and the hex test sits with the colour tests (mirrors `game/crates/sim/src/movement/tests.rs`).
- Inferred: what is still macroquad's is imported by name, not with `prelude::*`, so the `use` lines show what the switch has left to replace (mirrors `game/crates/game/src/main.rs`). The `From<Color>` impl at the end of `color.rs`, and the test `the_constants_match_macroquads`, go when the game switches over.
- 2026-12-22: `Gpu::with_surface` hasn't run with a real window yet, since `cargo test` has none. Its first real run is when the game switches over.
- Inferred: `GpuError` is an enum with a hand-written `Display` that holds wgpu's message, with no error crate (mirrors the `Display` of `AssetError` in `game/crates/data/src/assets.rs`). Its messages start with "Graphics Error:" (mirrors `game/crates/data/src/debug.rs`).
- Inferred: a lost device panics with a message instead of being made again (mirrors `global_panic!` in `game/crates/data/src/debug.rs`).
- 2026-12-23: wgpu's backends are Metal, Vulkan and DirectX 12 (the Graphics backends row above). Vulkan is also for Linux in CI ([general-headless-workflow](general-headless-workflow.md)). On Windows, Vulkan is used before DirectX 12 for the same kind of GPU. No DLL has to be shipped: wgpu uses the shader compiler that comes with Windows.
- 2026-12-23: DirectX 12 has never been run. From macOS, the workspace only type-checks for Windows (`cargo +stable check --target x86_64-pc-windows-msvc`, where that toolchain has the target).
- Inferred: a real GPU is preferred to a software driver, and a discrete one to an integrated one. Nothing in the repo sets a precedent.
- Inferred: `Gpu`'s tests are in `gpu/tests.rs` (mirrors `game/crates/render/src/color/tests.rs`).
- Inferred: `Painter` holds what is made once (the pipelines, the sampler, a white pixel) and makes the sprites, and a `Canvas` lasts for one picture and is sent by `finish` (mirrors the Drawing calls row above).
- Inferred: an opaque canvas stays opaque under half-transparent things. In macroquad they make the canvas see-through too, and the window then darkens them. Nothing in the game shows it today (mirrors "What the player sees and does stays the same" at the top). To reverse it, change `blend` in `painter.rs`.
- Inferred: `Canvas::sprite` takes a `SpriteParams` with a `Default` (mirrors macroquad's `DrawTextureParams`, which the call sites use now).
- Inferred: `Canvas::quad` writes its numbers as bytes itself, with no `bytemuck` crate (mirrors `GpuError` in `game/crates/render/src/gpu.rs`, written by hand instead of adding a crate). Panics about drawing start with "Graphics Error:" (mirrors the same file).
- Inferred: `Canvas`'s tests are in `canvas/tests.rs` (mirrors `game/crates/render/src/gpu/tests.rs`).
- 2026-12-23: some pixels of inventory items will differ from the "before" frames. A 32-pixel item drawn at 120 has, in every 15th row and column, pixel centres exactly between two of the item's pixels, and rounding noise picks the side. macroquad draws its canvas upside down, so its noise differs. In a scratch copy, 161 of the 14,400 pixels in the first slot of the inventory frame differed. With the same code drawing upside down (`corners[i].y * 2.0 / size.y - 1.0` in `Canvas::quad`, and the rows read bottom up), none did. So this isn't imitated. The comparison of "after" frames can show the cause the same way. The main menu's background and play button matched exactly.
- 2026-12-23: a tooltip's letters can also have rows or columns shifted by one pixel when the mouse is at a half-pixel position, since the pixel centres are then exactly between two of a letter's pixels. macroquad does this too, in other places. The "before" frames don't show it, since their mouse is at whole pixels. Rounding the tooltip's position cures it; it changes behaviour, so it has its own step after the comparison. An item picked up with the mouse is drawn at 120 like one in a slot, so it has the difference above wherever the mouse is, and rounding wouldn't help.
- 2026-12-23: expect alpha 255 everywhere in the "after" frames, also in the one with a baked sprite. Its lower alpha came from macroquad smoothing the sprite.
- 2026-12-23: the game already uses the new decoding and baking. Only the last step, from `Pixels` to a texture, is still macroquad's: `texture` in `sprites.rs`. The switch gives `sprites::init` the `Painter`, calls `Painter::sprite` there, makes the registry a `Registry<Sprite>`, and takes the comparison with macroquad out of `every_png_decodes_as_macroquad_does`.
- 2026-12-23: all 35 PNGs decode to the bytes macroquad's loader gives. 33 are RGBA, `test:acacia_log` is RGB with a gamma and a colour profile, which both ignore, and `test:basalt_top` has a palette. All have 8 bits a channel, and none has partial alpha.
- Inferred: PNGs are decoded with the `png` crate, version 0.18 (mirrors the winit version row above: the newest stable release). macroquad's loader uses 0.17 of the same crate, through `image`.
- Inferred: a PNG that doesn't decode still stops the game at start, now with its key in the message (mirrors `game/crates/render/src/sprites.rs` before the change, where macroquad's loader panicked with no name).
- Inferred: baked sprites get nearest filtering now, not at the switch, since they are made by the same function as the others (mirrors "The canvas" in [rendering](../spec/rendering.md#the-canvas)). No asset uses one yet.
- Inferred: the tests are in `pixels/tests.rs` and `sprites/tests.rs` (mirrors `game/crates/render/src/canvas/tests.rs`).
- Inferred: in `sprites.rs`, `load_from` is handed the PNGs and the modular sprites, and `bake` the palette lookup, so that tests can use ones no asset has. Nothing in the repo sets a precedent.
- 2026-12-23: the new text matches macroquad's exactly. In a scratch copy, `Canvas` drew the text of both instance screens, the Close button and the tooltip, with no pixel different from the "before" frames. So the comparison of "after" frames should find no difference in letters. Pixel density gives none either, since macroquad's `dpi_scale` was 1.
- 2026-12-23: the game measures text with `Font::measure_text` now, and draws it with macroquad. 42,706 measurements at 131 sizes equalled those of a copy of macroquad's own code. The one difference is text with no letters: macroquad's height is minus infinity, and ours is 0. Nothing draws such text.
- 2026-12-23: every letter has hard edges at sizes that are multiples of 8, and soft ones at others. The font has no kerning.
- 2026-12-23: adding `fontdue` 0.9.5 moves macroquad to it from 0.9.3, since Cargo keeps one 0.9 version. All 313 letters are identical in both, at every size from 8 to 128.
- Inferred: `fontdue` is the newest stable release (mirrors the winit version row above).
- Inferred: a missing or broken font stops the game at start, naming the file, in place of the fallback (mirrors `decode` in `game/crates/render/src/sprites.rs`).
- Inferred: `font::get` is a static, as the sprites and the data are (mirrors `game/crates/render/src/sprites.rs`). It holds no graphics resource, so there is still no global drawing context. The letters' textures belong to the `Painter`.
- Inferred: a full texture of letters is kept and another is added, where macroquad makes a bigger one and copies. Its size, 512, is macroquad's (mirrors `Atlas` in macroquad's `text/atlas.rs`).
- Inferred: a font size's fraction is dropped, as at the call sites before (mirrors `game/crates/render/src/text.rs` before the change).
- 2026-12-23: the game draws with wgpu, and winit opens the window. Nothing in the code uses macroquad any more: `#[macroquad::main]` had to go in the same commit, since only one library can run the event loop. The next step only takes it out of the manifests and their comments.
- 2026-12-23: in a scratch copy, `draw_frame` drew all 13 "before" frames. The ten that a player can reach (menus, instance screens, play) have no pixel different. The inventory ones differ only as the notes above say.
- 2026-12-23: scratch copies with a small window ran for 200 and 300 frames on the owner's display (2940x1912, 60 Hz, 2 pixels to a point). The surface was `Bgra8Unorm`, though Metal lists `Bgra8UnormSrgb` first. Frames were 16.6 ms apart. A resize, a surface made again, a hidden window and closing all worked. So did quitting as Cmd+Q does (code 0), and a panic while starting or in play gave its message and code 101. Fullscreen, real keys and the mouse weren't tried. A minimised window kept going too, but in play the player sinks into the ground and climbs back out, both on minimising and on coming back. The macroquad build does the same, so it isn't fixed here ("A long frame" in [main-loop](../spec/main-loop.md#edge-cases)).
- Inferred: the colours of the window are the display's own, with no conversion on macOS (mirrors "What the player sees and does stays the same" at the top). wgpu's default would convert them from sRGB, which dulls them on a wide-gamut display. To reverse it, use `SurfaceColorSpace::Auto` in `window_surface.rs`.
- Inferred: while the window is hidden the game goes on, a little under 60 times a second, without drawing on it (mirrors macroquad on macOS, which does the same).
- 2026-12-23: winit's Windows code asks for a redraw with a message that a minimised window doesn't get, so the timer runs after every frame, not only after one that wasn't shown. Neither this nor Wayland, where the surface has to be dropped before the event loop, has been run. In the scratch copy, leaving out every tenth request didn't stop the game.
- Inferred: the first frame lasts a 60th of a second, and a long one isn't cut short (mirrors macroquad's `get_frame_time`, and "A long frame" in [main-loop](../spec/main-loop.md#edge-cases)).
- Inferred: when the window loses focus, held keys and the mouse button are let go, and that isn't a click. Letting the button go counts as a click only if its press is still held.
- Inferred: `Key` and its places on the keyboard come from one list, the macro `keys!`, so a key can't be added without its place (mirrors `global_panic!` in `game/crates/data/src/debug.rs`, the repo's other macro).
- Inferred: the game can't start without a window or a graphics adapter. It prints the message on stderr and exits with 1 (mirrors "Exit codes" in [headless-render](../spec/headless-render.md#exit-codes-planned)).
- Inferred: `render` keeps the window's surface (`WindowSurface`), so `game` names no wgpu type (mirrors "`game` draws through it and never calls wgpu to draw" in [rendering](../spec/rendering.md#the-2d-layer)).
- Inferred: on macOS, a click that brings the window forward isn't a click in the game (mirrors macroquad: miniquad 0.4.8 doesn't implement `acceptsFirstMouse:`, and AppKit's default is no). winit's default is yes, so `config.rs` turns it off. This comes from the sources of both. In a small window it worked with clicks sent by a program; a real mouse click hasn't been tried.
- Inferred: `glam` stays at 0.27 without macroquad (mirrors "No other version changed" in [architecture](../features/architecture.md#changes)). Nothing needs a newer one. The workspace also compiles with 0.34.4, with no code changed, but the tests weren't run on it.
- Inferred: the crate-graph script also looks for `raw-window-handle`, to cover "or any other" (mirrors the crate graph's rules in [architecture](../spec/architecture.md#crate-graph)).
- Inferred: the script reads dependencies for every system and with every feature (mirrors "never depend" in the same rules).
- 2026-12-23: the "after" frames were drawn by `draw_frame` in a patched copy of 257cdeb, and compared with the "before" ones pixel by pixel. The main menu (also hovered), both instance screens and the six places in play are identical, letters included. The inventory differs in 161 pixels, with the tooltip in 160, and with the baked sprite in 2,879, all inside the item sprites; the baked sprite also has 1,584 pixels whose alpha was below 255 and now isn't. A player can't reach any of these three today.
- 2026-12-23: each difference was explained by putting macroquad's way back in the copy. Drawing upside down removes all 161 and 160, and 161 of the 2,879. Smoothing the baked sprite removes the other 2,718. Blending alpha as colour is blended, together with the smoothing, removes the 1,584. With all three, the 13 frames are identical, alpha included.
- 2026-12-23: no "before" frame and no test covered three things: the magenta square for a missing tile sprite, a tooltip at a half-pixel mouse position (tested since), and an item held by the mouse or the `Close` button hovered or pressed. The square was checked once in the copy: right place, right colour. The game can't show any of them today.
- Inferred: the comparison isn't kept in the repo (mirrors the "before" frames above), since its "before" half can't be made again without macroquad.
- 2026-12-23: `draw_rich_text` rounds its corner, so everything in a tooltip moves together: the window, the rule and the letters. That is enough for every letter, since at a `FONT_SIZE` of 32 every letter's step is a multiple of 4, and a centred line starts at a whole pixel too. Without rounding, 60 of 60 tooltips at half-pixel positions matched none of the four whole ones around them, and 420 of 420 at other fractions already looked like the nearest. So only the half-pixel ones change. In a window of 3840x2160 every second mouse position is one; in 2940x1912, the owner's, none is.
- Inferred: the tooltip goes to the nearest whole pixel, not down (mirrors `draw_tiles` in `game/crates/render/src/scene.rs`). Down would also move tooltips that look right now.
- Inferred: the rounding is in `draw_rich_text`, not in `draw_tooltip` (mirrors `draw_tiles` too, which rounds where it draws). The tooltip is its only use, and `test:iron_axe`, the only item, doesn't parse, so a test can't call `draw_tooltip`.
- Inferred: the mouse's position in `Inputs` isn't rounded, so hovering and clicks stay exact, and neither is an item held by the mouse (the note on tooltips above says why).
- Inferred: the spec sections on the device, the 2D layer and the window are headings of their own, in place of "The wgpu rewrite (planned)" (mirrors [_template.md](../spec/_template.md), where Behaviour describes what is built).
- Inferred: the steps of [headless-render-frame](headless-render-frame.md) are rewritten for what exists now, with their number unchanged (mirrors its own first step, which asked for it).
- Inferred: the step of [debug-tools-frame-log](debug-tools-frame-log.md) that the switch finished is ticked, not deleted (mirrors the first two steps of [headless-render-frame](headless-render-frame.md)).
- Inferred: `README.md` says which graphics driver the game needs, and that Linux and Windows haven't been tried since the switch (mirrors the DirectX 12 gotcha in [rendering](../features/rendering.md#gotchas)).
