# debug-tools-overlay

Draw what the simulation knows over what it looks like: a picture alone doesn't show why a body stopped.

- **Feature:** `debug-tools` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 0/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `--overlay` with `--out` shows the player's hitbox, the solid tiles near it and its velocity, and a key shows the same in a window.

## Steps

- [ ] Give `draw_scene` and the overlay one shared function from blocks to canvas pixels. `draw_scene` and `draw_player` each have their own copy today.
- [ ] Draw each creature's hitbox, in another colour when it is grounded; its velocity as a line; and the outline of the solid tiles `handle_collisions` looks at.
- [ ] Write the position, velocity, grounded state and tick in a corner.
- [ ] Add `--overlay`, and a key in a window. Ask the owner which key; Period is the debug printout.
- [ ] The overlay reads the state and never changes it: a run with it and one without end in the same digest.
- [ ] Mark it built in [the debug-tools spec](../spec/debug-tools.md#the-overlay) and [the status table](../spec/headless-render.md#status).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/render/src/overlay.rs` (new), `game/crates/render/src/scene.rs`, `game/crates/render/src/player.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`, `game/crates/game/src/in_game.rs`

## Notes

- 2026-12-22: after [headless-render-frame](headless-render-frame.md).
