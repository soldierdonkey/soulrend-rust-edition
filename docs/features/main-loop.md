# main-loop

The window, the frame and the game states. Behaviour is in the spec: [main-loop](../spec/main-loop.md).

## Files

- `game/crates/game/src/main.rs`: start-up, the frame, the canvas scaled to the window
- `game/crates/game/src/config.rs`: the window's settings
- `game/crates/game/src/runtime.rs`: `Runtime`, `Inputs`, `Key`, and where the canvas sits in the window (`letterbox`)
- `game/crates/game/src/runtime/tests.rs`: tests of window positions on the canvas
- `game/crates/game/src/state.rs`: `GameState` and `InGameState`
- `game/crates/game/src/in_game.rs`: one frame of play: input, movement, drawing
- `game/crates/game/src/controls.rs`: `Inputs` into `Actions`
- `game/crates/game/src/controls/tests.rs`: its tests

## How it works

`main` makes an `Inputs` each frame, then matches on `GameState` and hands it down as `&Inputs`. `Inputs::from_macroquad` is the only place that asks macroquad for input, and a test can build an `Inputs` by hand. Each state's function updates and draws in one call and may replace the state.

## Config / tunables

None.

## Tests

- `runtime/tests.rs`: window positions on the canvas, with and without black bars.
- `controls/tests.rs`: which keys give which `Actions`.
- By hand, with `cargo run`: reading the real keyboard and mouse, the state changes and the drawing.

## Changes

- 2026-12-22: `main` and `runtime` use `render`'s `Color` and `glam`'s `Vec2`; what is still macroquad's is imported by name. Behaviour is unchanged.
- 2026-12-22: all input goes through `Inputs`, passed down each frame, in place of the static `INPUT` and direct macroquad calls. Behaviour is unchanged.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

- `in_game` updates and draws together, so it can't run headless as it is ([main-loop-fixed-tick](../todo/main-loop-fixed-tick.md)).
- `#[macroquad::main]` opens the window before `main`'s body runs.
