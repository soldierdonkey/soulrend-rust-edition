# main-loop

The window, the frame and the game states. Behaviour is in the spec: [main-loop](../spec/main-loop.md).

## Files

- `game/crates/game/src/main.rs`: start-up, by the command line ([headless-render](headless-render.md)), and the exit code
- `game/crates/game/src/app.rs`: the window, through winit: when to draw a frame, its events, closing
- `game/crates/game/src/app/tests.rs`: tests of the frame time and of what the window starts in
- `game/crates/game/src/frame.rs`: `new_painter` and `new_canvas`, what a frame needs; `draw_frame`, one frame of any state on the canvas; and `draw_canvas_on_window`
- `game/crates/game/src/frame/tests.rs`: tests that draw real states of the game
- `game/crates/game/src/input_state.rs`: `InputState`, winit's keyboard and mouse events into an `Inputs` for each frame
- `game/crates/game/src/input_state/tests.rs`: its tests
- `game/crates/game/src/config.rs`: the window's settings
- `game/crates/data/src/key.rs`: `Key`, the keys the game uses
- `game/crates/game/src/runtime.rs`: `Runtime`, `Inputs`, `key_from_code`, and where the canvas sits in the window (`letterbox`)
- `game/crates/game/src/runtime/tests.rs`: tests of window positions on the canvas
- `game/crates/game/src/state.rs`: `GameState` and `InGameState`
- `game/crates/game/src/in_game.rs`: a frame of play in three calls: `read_inputs`, `advance` and `draw`
- `game/crates/game/src/in_game/tests.rs`: its tests
- `game/crates/game/src/tick_clock.rs`: `TickClock`, frame times into ticks
- `game/crates/game/src/tick_clock/tests.rs`: its tests
- `game/crates/sim/src/step.rs`: `sim::step`, one tick of the simulation, and `TICK_TIME`
- `game/crates/sim/src/step/tests.rs`: its tests
- `game/crates/game/src/controls.rs`: `Inputs` into `Actions` (their `clear_presses` is in [movement](movement.md)'s `actions.rs`)
- `game/crates/game/src/controls/tests.rs`: its tests

## How it works

`main` parses the command line. With no options, or with `--test-scene` or `--script`, it parses the assets, reads the params, the game's own or those of `--data` ([data](data.md)), and calls `app::run` (a headless run never does), which gives winit an `App`. The first `Runtime`, which holds the `Params`, is made before that, by `first_state`: in the main menu, or already in play for a test scene (`Runtime::start`) or a script (`Runtime::play`). With `--record`, `App::save_recording` writes the file ([debug-tools](debug-tools.md#replays)). When winit is ready, `App` opens the window and makes everything that needs it (`OpenGame`): the window's surface, the `Painter` with its sprites (`new_painter`) and the canvas.

After each frame that was shown, `App` asks winit for the next one. Showing the finished picture waits for the display, which sets the pace, except with `--no-vsync`. After every frame `App` also sets a timer of a 60th of a second, which starts the next frame if nothing else has. That is what paces the game while the window is hidden, and it covers a request that is lost: Windows drops it when the window is minimised.

After the last tick of a script, or once `--seconds` are up (`time_is_up`), `App` ends the loop.

When the loop ends, `exiting` saves a recording, drops `OpenGame`, and the surface with it, while the event loop still exists, and prints the frame times ([debug-tools](debug-tools.md#the-frame-log)).

winit reports keys and the mouse as events. `InputState` collects them, and makes one `Inputs` for each frame, which is handed down as `&Inputs`. A test can build an `Inputs` by hand, or give `InputState` keys and positions.

`draw_frame` first runs play, if that is the state: `InGameState::read_inputs`, `advance` and `draw`, in that order, then the hotbar, if no screen is open, and the prompt. Then `Runtime::update_screen` draws the screen on top, if there is one, and carries out clicks, keys and Escape, in every state ([menus](menus.md#how-it-works)). Every change of state goes through `Runtime::enter`, which finishes a recording. `read_inputs` also handles E, and gives the ticks nothing from the keyboard while a screen is open ([menus](menus.md#how-it-works)). `advance` asks `TickClock` how many ticks are due and has the only call to `sim::step` in play, except that a script's ticks go through `Playback::step` ([debug-tools](debug-tools.md#replays)). Before each tick it keeps a copy of every creature in `previous`, in the order of `Instance::creatures`, and `shown` gives each one between that copy and the current one. `draw` leaves out those that don't share the player's scene (`Creature::shares_scene`). It needs a `Painter` but no window, so tests and headless runs can call it and read the canvas back with `Gpu::read`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `TICK_TIME` | `game/crates/sim/src/step.rs` | 1/60 s | How long one tick is |
| `MAX_TICKS` | `game/crates/game/src/tick_clock.rs` | 6 | The most ticks in one frame. Below 10 frames a second play slows down |

## Tests

- `runtime/tests.rs`: window positions on the canvas, with and without black bars; and the stack of screens ([menus](menus.md#tests)).
- `controls/tests.rs`: which keys give which `Actions`, that a press of a key or a mouse button stays until a tick has had it, and which of two number keys counts.
- `tick_clock/tests.rs`: 60 ticks a second at any frame rate, a stall cut short, and how far it is to the next tick.
- `in_game/tests.rs`, with no graphics device: the same keys give equal states at five frame times, a stall of 100 ms doesn't pass the player through a tile, a dash waits for a tick and counts once, a tap on W between two ticks jumps once, a mouse button between two ticks counts once, a held W jumps as it did without the press, a script in play ends as it does headless, what is shown of each creature between two ticks, that the next tick starts from the last one, and the keys while a screen is open ([menus](menus.md#tests)).
- `input_state/tests.rs`: presses, repeats, what each mouse button asks for, taps between two frames, losing focus, and a resize with the mouse still.
- `frame/tests.rs`: every state draws with no window; the main menu's background reaches the corners; how high the instance manager's text is; the play button's place, its looks and its click; Space and Escape through the states; that W or a mouse button pressed in a menu does nothing in the new instance; a test scene, from its first frame to Escape; a script, which only Escape gets out of; walking only when time passes; the player drawn between two ticks; where a tile is drawn; that the player is drawn in play, over a dummy, that a dummy is drawn where it stands and not from another scene or world, and that the view follows the player and not a dummy; the debug overlay ([debug-tools](debug-tools.md#tests)); the inventory screen's axe and its tooltip; a screen open over play, and play's hotbar ([menus](menus.md#tests)); and the canvas upright between black bars. They need a GPU or a software graphics driver.
- `game/crates/sim/src/step/tests.rs`: 600 ticks twice give equal states, one different tick doesn't, a step moves the player by one tick, and dummies too ([combat](combat.md#tests)), each movement value changes a run, and a picked slot stays picked.
- `app/tests.rs`: the frame time, and what the window starts in: the menu, a test scene or a script; and when `--seconds` are up.
- By hand, with `cargo run`: how smooth motion looks, the window itself, the click that brings it forward on macOS, when `App` starts a frame, closing, and the real keyboard and mouse.

## Changes

- 2026-12-27: `InGameState` has `refused`, for the flash of the stamina's bar ([menus](menus.md#changes)).
- 2026-12-26: left Shift, `Key::ShiftLeft`, is held as `Actions::grab`, for the ledge climb. Not checked in the running game.
- 2026-12-25: `InputState::mouse_input` chooses what each mouse button does, where `app.rs` did, so that a test covers it. Nothing a player sees changed: headless pictures and runs were the same before and after, digests included.
- 2026-12-25: `sim::step` hands the player to each dummy that asks for its swing, so that it can [turn to them](combat.md#changes).
- 2026-12-25: `sim::step` lets each dummy ask for its swing before the creatures act ([combat](combat.md#changes)).
- 2026-12-25: the test of a click that swings allows for a [miss](combat.md#changes) that ends the swing.
- 2026-12-25: once every creature has acted, `sim::step` finds and applies the tick's hits ([combat](combat.md#changes)).
- 2026-12-25: the left mouse button is `Actions::strike` and the right one `Actions::parry`, by the new `Inputs::mouse_pressed` and `right_pressed`. Nothing acts on them yet: headless pictures and runs were the same before and after, but for the digests, which cover the new fields. Not checked in the running game.
- 2026-12-25: play draws every creature in the player's scene, the player last. `InGameState::previous` has them all ([combat](combat.md#changes)). With only the player no pixel changed. Not checked in the running game.
- 2026-12-25: added `Key::Digit1` to `Key::Digit9`, winit's names for 1 to 9 above the letters. They pick a hotbar slot ([items](items.md#changes)). Not checked in the running game.
- 2026-12-25: `GameState::Menu` holds a stack of screens, in place of `MainMenu`, `InstanceManager` and `InstanceCreator` ([menus](menus.md)). `draw_frame` returns the actions carried out too, so `draw_screen` in `frame.rs` is gone.
- 2026-12-25: `Key` is in `data`, so that a screen's file can name one. `key_from_code` in `runtime.rs` has their places on the keyboard.
- 2026-12-25: `Inputs::mouse_down` and `mouse_released` hold where the press began, for the [menus](menus.md).
- 2026-12-24: added `Key::E` and `Runtime::escape`. `read_inputs` ignores the keys for the player while a screen is open ([menus](menus.md)).
- 2026-12-24: the fixed tick (`main-loop-fixed-tick`) is finished. The owner checked it in the running game: walking, jumping, taps on W, losing focus and minimising.
- 2026-12-24: `main` reads the params before anything runs, and `Runtime::params` holds them ([data](data.md)). A params file that can't be read is a message and exit code 1. The window wasn't opened to check.
- 2026-12-23: `--seconds N` closes the window by itself ([debug-tools](debug-tools.md#the-frame-log)). Not checked by opening the window.
- 2026-12-23: `draw_frame` returns `Parts`, how long the ticks, the scene and the screen took ([debug-tools](debug-tools.md#the-frame-log)).
- 2026-12-23: the game prints its frame times when it closes ([debug-tools](debug-tools.md#the-frame-log)). Not checked by opening the window.
- 2026-12-23: added `InGameState::open_screen`, which `draw_state` draws over play in place of a commented-out call ([menus](menus.md)). `draw_screen` sets it. Nothing in play does.
- 2026-12-23: `InGameState::draw` draws the debug overlay if `Runtime::overlay` is set, which `--overlay` and the new key Comma do ([debug-tools](debug-tools.md#the-overlay)). Without it, play is drawn as before.
- 2026-12-23: added `draw_screen`, for headless pictures of menu screens ([headless-render](headless-render.md)). It and `draw_frame` share `draw_state`. The window draws as before, by the tests; it wasn't opened.
- 2026-12-23: `--record` saves what is played ([debug-tools](debug-tools.md#replays)). Play goes back to the instance manager by `Runtime::open_instance_manager`.
- 2026-12-23: `--script` plays a [replay](debug-tools.md#replays) in the window, which closes at its end. `Runtime::start` and `Runtime::play` replace `Runtime::in_test_scene`. Not checked by opening the window.
- 2026-12-23: added `InGameState::camera`, for a headless picture of another place ([headless-render](headless-render.md)). Play never sets it.
- 2026-12-23: the `Painter` and its sprites are made by `new_painter`, which the window, the tests and headless runs share. Behaviour is unchanged. The window wasn't opened to check.
- 2026-12-23: a tap on W that starts and ends between two ticks jumps, by the new `Actions::jump` ([movement](movement.md)). Not checked in the running game.
- 2026-12-23: `--test-scene NAME` starts the window in a [test scene](debug-tools.md), with no menu first. Tested by the state it starts in, not by opening the window.
- 2026-12-23: with `--headless`, `main` calls `headless::run` in place of `app::run` ([headless-render](headless-render.md)).
- 2026-12-23: play runs in ticks of a 60th of a second, at most 6 in a frame, and is drawn between the last two. A dash waits for the next tick. This cures the fault where the player sank into the ground after a stall. A frame between two ticks was checked by its pixels, in a test.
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

- Whatever moves a creature at once, such as a change of scene, must also set its entry in `InGameState::previous`, or it is drawn sliding there for a tick. Nothing does yet. The entries match the creatures by their place, so adding or removing a creature has to change `previous` too.
- `draw_frame` with a frame time of 0 runs no tick. To draw an instance exactly as it is, give it a new `InGameState`, whose `previous` is the current creatures. One that has been played is drawn between its last two ticks.
- The game hasn't been run on Windows or Linux since the move to winit. What `app.rs` does for a minimised window on Windows, and for Wayland, comes from winit's source.
- On macOS, Cmd+Q ends the process inside winit, so nothing after `app::run` happens; `exiting` still does. So the frame times are printed there. The close button does return from it.
- `exiting` doesn't run after a panic in a frame. So `App::frame` catches one, saves the recording and carries the panic on.
- On macOS a panic can't pass through the code that calls `resumed`: the process would abort. So `resumed` catches one, and `run` carries it on.
- Add a key to the list in `keys!` in `key.rs`. The game then doesn't compile until `place_of` in `runtime.rs` says where it is on the keyboard.
