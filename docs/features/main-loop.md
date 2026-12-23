# main-loop

The window, the frame and the game states. Behaviour is in the spec: [main-loop](../spec/main-loop.md).

## Files

- `game/crates/game/src/main.rs`: start-up, the frame, the canvas scaled to the window
- `game/crates/game/src/config.rs`: the window's settings
- `game/crates/game/src/runtime.rs`: `Runtime`, `Inputs` and the mouse position
- `game/crates/game/src/state.rs`: `GameState` and `InGameState`
- `game/crates/game/src/in_game.rs`: one frame of play: input, movement, drawing
- `game/crates/game/src/controls.rs`: the keyboard into `Actions`

## How it works

`main` matches on `GameState` each frame. Each state's function updates and draws in one call and may replace the state.

## Config / tunables

None.

## Tests

None. By hand: `cargo run`.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

- `in_game` updates and draws together, so it can't run headless as it is ([main-loop-fixed-tick](../todo/main-loop-fixed-tick.md)).
- `#[macroquad::main]` opens the window before `main`'s body runs.
