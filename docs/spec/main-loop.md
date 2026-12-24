# main-loop

## Summary

The main loop reads input, updates and draws the current game state on the canvas, and scales the canvas to the window. The game state says which screen is showing.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).
- The Window and input row in [decisions](../decisions.md#decisions).
- The Tick row in [decisions](../decisions.md#decisions).

## Model

- **`Runtime`** (`game`): `current_state: GameState`.
- **`GameState`** (`game`): `MainMenu`, `InstanceManager`, `InstanceCreator` or `InGame(InGameState)`.
- **`InGameState`** (`game`): `instance: Instance`, the simulation's whole state ([world](world.md#model)), and `actions: Actions`, what the player asks for.
- **`Inputs`** (`game`): one frame's keyboard and mouse. `mouse_position` is in canvas pixels, `mouse_down` is the left button held and `mouse_released` the left button let go since the last frame. `keys_down` and `keys_pressed` are the `Key`s held and just pressed.
- **`Key`** (`game`): a key the game uses, named by its place on a US keyboard.
- **`InputState`** (`game`): the keyboard and mouse between frames, from which each frame's `Inputs` is made.

## Behaviour

### Start

The command line is parsed first, and only one with no options opens the game ([headless-render](headless-render.md)). From there the order matters. `data::assets::init` parses the assets and returns the ones that failed, which are printed to stderr. Then the window opens fullscreen, without changing the display's resolution, and the graphics device with it. `render::sprites::init` makes the textures, which needs the device. The registries' contents are then printed to stdout.

If the window or the graphics device can't be opened, the game prints why on stderr and exits with code 1.

### The frame

1. Turn what the keyboard and mouse did since the last frame into an `Inputs`, once, and set the debug flag if Period was pressed. The rest of the frame is handed that `Inputs`.
2. Run the current state, which updates and draws on the canvas. A menu does both in one call.
3. Draw the canvas to the window, scaled to fit and centred, with black bars, and wait for the display to take it (vsync).

The frame time is from the start of the last frame to the start of this one. The first frame counts as a 60th of a second. While the window is hidden, step 3 is left out and the game goes on: a timer starts a frame a 60th of a second after the last one ended.

In game, step 2 is three calls on `InGameState`. `read_inputs` turns the `Inputs` into `Actions`. `advance` moves the player by the frame time, and needs no graphics device. `draw` draws the scene centred on the player, then the player, and changes nothing.

### Game states

```mermaid
stateDiagram-v2
    [*] --> MainMenu
    MainMenu --> InstanceManager: play button
    InstanceManager --> InstanceCreator: Space
    InstanceManager --> MainMenu: Escape
    InstanceCreator --> InGame: Space
    InstanceCreator --> InstanceManager: Escape
    InGame --> InstanceManager: Escape
```

Leaving `InGame` drops the instance: nothing is saved.

### The tick

`sim::step(instance, actions)` is one tick: it moves an `Instance` on by `TICK_TIME`, a 60th of a second. It reads no clock and nothing random, so the same instance and `Actions` always give the same result. The `Actions` it was given stay in `Player::actions`, and `Instance::tick` counts the ticks.

Not built yet: play still steps once a frame, by the frame time. The simulation will step 60 times a second, apart from drawing. Drawing goes between the last two ticks, so motion is smooth at any frame rate ([main-loop-fixed-tick](../todo/main-loop-fixed-tick.md)).

### Window and input

The window, the keyboard and the mouse come from winit. It reports key and button events, so `game` keeps which are held and which were just pressed (`InputState`). A press and release between two frames count in the next one. A held key's repeats don't count as presses. Keys go by their place on the keyboard, whatever the layout.

The window is drawn at the display's physical pixels, so the picture is sharp on a high-density display. Its colours are in [rendering](rendering.md#the-window).

When the window loses focus, every key and the mouse button are let go, and that isn't a click. On macOS, a click on the window while another app is in front only brings the window forward: the game doesn't get it. The close button ends the game, and so does Cmd+Q on macOS.

## Interfaces

- **Reads:** the keyboard and mouse, through winit's events, in `game/crates/game/src/app.rs` only.
- **`draw_frame`**, on a canvas from `new_canvas`: one frame of any state, with no window.
- **Calls:** `sim` to move the player, `render` to draw.
- **Writes:** `data::debug::set_debug_frame`, once per frame.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `TICK_TIME` | `game/crates/sim/src/step.rs` | How long one tick is | s |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | The canvas size | canvas pixels |

## Edge cases

- **A long frame** moves the player by its whole length in one step. At 60 fps that is small; after a stall a fast body can pass through a tile. **Known fault:** on macOS, minimising the window and bringing it back each stop the loop for about 0.6 s. In play, the step after that sinks the player into the ground, and they climb back out over the next few frames. Capping the ticks in one frame will cure it ([main-loop-fixed-tick](../todo/main-loop-fixed-tick.md)).
- **The mouse over a black bar** has a position outside the canvas. It isn't clamped, so a widget at the edge doesn't light up.
- **A window with no size**, such as a minimised one on Windows, counts as hidden. The mouse keeps its place on the canvas.

## Deferred

None.

## Rationale

None.
