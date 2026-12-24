# debug-tools-overlay

Draw what the simulation knows over what it looks like: a picture alone doesn't show why a body stopped.

- **Feature:** `debug-tools` ([doc](../features/debug-tools.md))
- **Added:** 2026-12-22
- **Progress:** 8/9 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `--overlay` with `--out` shows the player's hitbox, the solid tiles near it and its velocity, and a key shows the same in a window.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Key | Comma turns the overlay on and off in a window. It is next to Period, the other debug key |
| Which tiles are outlined | Inferred: those that both passes of `handle_collisions` look at from where the body is after the tick. The tick's own search would need a field in the state |
| Between two ticks | Inferred: the hitbox and the velocity are drawn where the body is; the numbers, the colour and the tiles are the tick's (mirrors `InGameState::draw`, one `Creature::between` for the view and the body) |
| Order | Inferred: over the scene and the player, under the prompt and the menu screens (mirrors `draw_state` and `draw_screen`) |
| The numbers | Inferred: top left under the prompt, named as in the state dump (mirrors `StateDump`), in `text.size` |
| Colours, `LINE`, `VELOCITY_LINE_TIME`, `PANEL_WIDTH` | Inferred: constants in `overlay.rs` (mirrors `BACKGROUND` in `game/crates/game/src/frame.rs`). Their values have no precedent, so they are for the owner's look |
| Where the switch is | Inferred: `Runtime::overlay`, so it outlasts an instance (mirrors `Runtime::recording`) |
| `--overlay` in the window | Inferred: valid (mirrors `--test-scene`). With `--headless` it needs `--out` (mirrors `--camera`), and it can't go with `--screen`, `--list-screens` or `--check` (mirrors `Args::check_together`) |

## Steps

- [x] Use `view_corner` and `to_canvas`, in `game/crates/render/src/scene.rs`, for the overlay's places on the canvas, as `draw_scene` does.
- [x] Draw each creature's hitbox, in another colour when it is grounded; its velocity as a line; and the outline of the solid tiles `handle_collisions` looks at.
- [x] Write the position, velocity, grounded state and tick in a corner.
- [x] Add `--overlay`.
- [x] Add Comma to turn it on and off in a window.
- [x] The overlay reads the state and never changes it: a run with it and one without end in the same digest.
- [x] Mark it built in [the debug-tools spec](../spec/debug-tools.md#the-overlay) and [the status table](../spec/headless-render.md#status).
- [x] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.
- [ ] Checked by the owner in the running game ([the list](#to-check-in-the-running-game)). An agent can't open the window.

## To check in the running game

From `game/`. The game opens fullscreen.

- [ ] `cargo run`. Make an instance and press Comma: the overlay shows. Press it again: it goes. Leave with Escape while it shows, and make another instance: it shows there too.
- [ ] With it on, walk and jump. The box stays on the body without shaking, is green on the ground and orange in the air, and the yellow line points where the player is going.
- [ ] The length of the yellow line feels right. It is `VELOCITY_LINE_TIME` in `game/crates/render/src/overlay.rs`.
- [ ] The tiles near the player are outlined, the numbers can be read while they change, and the panel hides nothing that is needed.
- [ ] `cargo run -- --overlay --test-scene wall`. It is on from the start.
- [ ] `cargo run -- --script crates/game/tests/scripts/jump_the_gap.ron`. Comma shows and hides it while the script plays.

## Files

- `game/crates/render/src/overlay.rs`, `game/crates/render/src/lib.rs`
- `game/crates/sim/src/scene.rs`, `game/crates/sim/src/movement.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`, `game/crates/game/src/app.rs`
- `game/crates/game/src/in_game.rs`, `game/crates/game/src/frame.rs`, `game/crates/game/src/runtime.rs`

## Notes

- 2026-12-23: only the check in the running game is left. The outlines, the line, the numbers and the key are tested by their pixels, and pictures of five test scenes were looked at.
- 2026-12-22: after [headless-render-frame](headless-render-frame.md).
