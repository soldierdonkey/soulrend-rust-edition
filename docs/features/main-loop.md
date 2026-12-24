# main-loop

The window, the frame and the game states. Behaviour is in the spec: [main-loop](../spec/main-loop.md).

## Files

- `game/crates/game/src/main.rs`: start-up, by the command line ([headless-render](headless-render.md)), and the exit code
- `game/crates/game/src/app.rs`: the window, through winit: when to draw a frame, its events, closing
- `game/crates/game/src/app/tests.rs`: a test of the frame time
- `game/crates/game/src/frame.rs`: `draw_frame`, one frame of any state on the canvas, and `draw_canvas_on_window`
- `game/crates/game/src/frame/tests.rs`: tests that draw real states of the game
- `game/crates/game/src/input_state.rs`: `InputState`, winit's keyboard and mouse events into an `Inputs` for each frame
- `game/crates/game/src/input_state/tests.rs`: its tests
- `game/crates/game/src/config.rs`: the window's settings
- `game/crates/game/src/runtime.rs`: `Runtime`, `Inputs`, `Key`, and where the canvas sits in the window (`letterbox`)
- `game/crates/game/src/runtime/tests.rs`: tests of window positions on the canvas
- `game/crates/game/src/state.rs`: `GameState` and `InGameState`
- `game/crates/game/src/in_game.rs`: a frame of play in three calls: `read_inputs`, `advance` and `draw`
- `game/crates/sim/src/step.rs`: `sim::step`, one tick of the simulation, and `TICK_TIME`
- `game/crates/sim/src/step/tests.rs`: its tests
- `game/crates/game/src/controls.rs`: `Inputs` into `Actions`
- `game/crates/game/src/controls/tests.rs`: its tests

## How it works

`main` parses the command line. With no options, it parses the assets and calls `app::run`, which gives winit an `App`. When winit is ready, `App` opens the window and makes everything that needs it (`OpenGame`): the window's surface, the `Painter`, the sprites and the canvas.

After each frame that was shown, `App` asks winit for the next one. Showing the finished picture waits for the display, which sets the pace. After every frame `App` also sets a timer of a 60th of a second, which starts the next frame if nothing else has. That is what paces the game while the window is hidden, and it covers a request that is lost: Windows drops it when the window is minimised.

When the loop ends, `exiting` drops `OpenGame`, and the surface with it, while the event loop still exists.

winit reports keys and the mouse as events. `InputState` collects them, and makes one `Inputs` for each frame, which is handed down as `&Inputs`. A test can build an `Inputs` by hand, or give `InputState` keys and positions.

`draw_frame` matches on `GameState`. Each menu's function updates and draws in one call and may replace the state. Play is `InGameState::read_inputs`, `advance` and `draw`, in that order. It needs a `Painter` but no window, so tests and headless runs can call it and read the canvas back with `Gpu::read`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `TICK_TIME` | `game/crates/sim/src/step.rs` | 1/60 s | How long one tick is |

## Tests

- `runtime/tests.rs`: window positions on the canvas, with and without black bars.
- `controls/tests.rs`: which keys give which `Actions`.
- `input_state/tests.rs`: presses, repeats, taps between two frames, losing focus, and a resize with the mouse still.
- `frame/tests.rs`: every state draws with no window; the main menu's background reaches the corners; how high the instance manager's prompts are; the play button's place, its looks and its click; Space and Escape through the states; walking by the frame time; where a tile is drawn; that the player is drawn in play; the inventory screen's axe and its tooltip; and the canvas upright between black bars. They need a GPU or a software graphics driver.
- `game/crates/sim/src/step/tests.rs`: 600 ticks twice give equal states, one different tick doesn't, and a step moves the player by one tick.
- `app/tests.rs`: the frame time.
- By hand, with `cargo run`: the window itself, the click that brings it forward on macOS, when `App` starts a frame, closing, and the real keyboard and mouse.

## Changes

- 2026-12-23: `in_game` is split into `read_inputs`, `advance` and `draw`, so play can go on without drawing. The Period key now prints the player after the frame's movement; its first line used to be from before it. Nothing a player sees changed.
- 2026-12-23: added `sim::step`, one tick over an `Instance`. The game doesn't call it yet.
- 2026-12-23: `InGameState` holds an `Instance` ([world](world.md)) in place of a `Player` and an `Environment`. Behaviour is unchanged.
- 2026-12-23: `main` parses the command line before anything else ([headless-render](headless-render.md)).
- 2026-12-23: on macOS, a click that brings the window forward no longer presses what is under the mouse. It didn't with macroquad either.
- 2026-12-23: winit opens the window and reports input, in place of macroquad. Held keys and the mouse button are let go when the window loses focus. The window is drawn at the display's own resolution. `draw_frame` draws a frame of any state with no window. An error at start is a message and exit code 1, not a panic.
- 2026-12-22: `main` and `runtime` use `render`'s `Color` and `glam`'s `Vec2`; what is still macroquad's is imported by name. Behaviour is unchanged.
- 2026-12-22: all input goes through `Inputs`, passed down each frame, in place of the static `INPUT` and direct macroquad calls. Behaviour is unchanged.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

- The game hasn't been run on Windows or Linux since the move to winit. What `app.rs` does for a minimised window on Windows, and for Wayland, comes from winit's source.
- On macOS, Cmd+Q ends the process inside winit, so nothing after `app::run` happens; `exiting` still does. The close button does return from it.
- On macOS a panic can't pass through the code that calls `resumed`: the process would abort. So `resumed` catches one, and `run` carries it on.
- Add a key to the list in `keys!` in `runtime.rs`; the enum and its place on the keyboard both come from it.
