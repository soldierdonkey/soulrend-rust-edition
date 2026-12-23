# rendering

Textures, the font, and drawing scenes, windows and text. Behaviour is in the spec: [rendering](../spec/rendering.md).

## Files

- `game/crates/render/src/sprites.rs`: textures from the PNGs, baked modular sprites, the font
- `game/crates/render/src/scene.rs`: `draw_scene`: the tiles in view
- `game/crates/render/src/player.rs`: `draw_player`, which draws nothing yet
- `game/crates/render/src/threepatch.rs`: `draw_3_patch_window`
- `game/crates/render/src/rich_text.rs`: `draw_rich_text`
- `game/crates/render/src/text.rs`: `draw_line_of_text` and `measure_line_of_text`
- `game/crates/render/src/gpu.rs`: `Gpu`, the wgpu device and queue, and `GpuError`; not used by the game yet
- `game/crates/render/src/gpu/tests.rs`: its tests
- `game/crates/render/src/color.rs`: `Color`, its constants, and its bytes
- `game/crates/render/src/color/tests.rs`: its tests
- `game/crates/render/src/hex_to_color.rs`: a hex number into a `Color`
- `game/crates/data/src/palette.rs`: `Palette`, `HexColor` and `ModularSprite`
- `game/assets/soulrend/palettes/`, `game/assets/soulrend/window/`, `game/assets/config/`, `game/assets/entity/`: palettes, window skins, the font, an unused player sprite

## How it works

`sprites::init` makes every texture up front, then bakes modular sprites from them. Drawing functions look textures up by key each frame.

## Config / tunables

`FONT_SIZE`, `LINE_HEIGHT` and `PROMPT_FONT_SIZE` are listed in [data](data.md#config--tunables).

## Tests

- `color/tests.rs`: a `Color`'s bytes, `hex_to_color`, and that the constants equal macroquad's.
- `gpu/tests.rs`: `Gpu` opens with no window, and having no adapter, or a window that can't be drawn to, is an error. Opening with a real window isn't tested.
- By hand, with `cargo run`: all drawing.

## Changes

- 2026-12-22: `Gpu` opens a wgpu device, with or without a window. The game still draws with macroquad.
- 2026-12-22: `Color` and its constants are our own, `Rect` is `sim`'s, and `Vec2` comes from `glam`, in place of macroquad's. Colours are converted at each macroquad call. Values are unchanged.
- 2026-12-22: the font is now Soulrend MC (regular), replacing monogram, and all text uses it; buttons and prompts used macroquad's built-in font. It is about twice the size of monogram at the same font size, so `FONT_SIZE` halved and `LINE_HEIGHT` was split from it.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Baking reads the textures just made; before, it read the sprite registry before it was filled, so any modular sprite would have panicked. No asset uses one yet.

## Gotchas

- The `gpu` tests need a GPU or a software graphics driver, and fail without one.
- A `Color` becomes bytes by dropping the fraction, not rounding ([rendering](../spec/rendering.md#model)).
- Keep font sizes multiples of 8 ([rendering](../spec/rendering.md#the-font)).
- `draw_scene` and `draw_player` each work out the view's corner. Keep the two the same.
