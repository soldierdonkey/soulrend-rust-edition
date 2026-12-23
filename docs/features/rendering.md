# rendering

Textures, the font, and drawing scenes, windows and text. Behaviour is in the spec: [rendering](../spec/rendering.md).

## Files

- `game/crates/render/src/sprites.rs`: textures from the PNGs, baked modular sprites, the font
- `game/crates/render/src/scene.rs`: `draw_scene`: the tiles in view
- `game/crates/render/src/player.rs`: `draw_player`, which draws nothing yet
- `game/crates/render/src/threepatch.rs`: `draw_3_patch_window`
- `game/crates/render/src/rich_text.rs`: `draw_rich_text`
- `game/crates/render/src/hex_to_color.rs`: a hex number into a `Color`
- `game/crates/data/src/palette.rs`: `Palette`, `HexColor` and `ModularSprite`
- `game/assets/soulrend/palettes/`, `game/assets/soulrend/window/`, `game/assets/config/`, `game/assets/entity/`: palettes, window skins, the font, an unused player sprite

## How it works

`sprites::init` makes every texture up front, then bakes modular sprites from them. Drawing functions look textures up by key each frame.

## Config / tunables

None.

## Tests

None. By hand: `cargo run`.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Baking reads the textures just made; before, it read the sprite registry before it was filled, so any modular sprite would have panicked. No asset uses one yet.

## Gotchas

- `draw_scene` and `draw_player` each work out the view's corner. Keep the two the same.
