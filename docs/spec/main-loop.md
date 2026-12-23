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
- **`InGameState`** (`game`): `player: Player` and `environment: Environment`.
- **`Inputs`** (`game`): one frame's keyboard and mouse. `mouse_position` is in canvas pixels, `mouse_down` is the left button held and `mouse_released` the left button let go since the last frame. `keys_down` and `keys_pressed` are the `Key`s held and just pressed.
- **`Key`** (`game`): a key the game uses, named by its place on a US keyboard.

## Behaviour

### Start

The window opens fullscreen. The order matters: `data::assets::init` parses the assets and returns the ones that failed, which are printed to stderr; then `render::sprites::init` makes the textures, which needs the graphics context. The registries' contents are then printed to stdout.

### The frame

1. Read the keyboard and mouse into an `Inputs`, once, and set the debug flag if Period was pressed. The rest of the frame is handed that `Inputs`.
2. Point the camera at the canvas and run the current state, which updates and draws in one call.
3. Draw the canvas to the window, scaled to fit and centred, with black bars.

In game, step 2 is: turn the `Inputs` into `Actions`, move the player by the frame time, draw the scene centred on the player, then the player.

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

### The tick (planned)

The simulation will step 60 times a second, each step 1/60 s long, apart from drawing. Drawing goes between the last two ticks, so motion is smooth at any frame rate ([main-loop-fixed-tick](../todo/main-loop-fixed-tick.md)).

### Window and input (planned)

[The wgpu rewrite](rendering.md#the-wgpu-rewrite-planned) replaces macroquad's window, keyboard and mouse with winit's. winit reports key and button events, so `game` keeps which are held and which were just pressed. The window is drawn at the display's physical pixels, so the picture is sharp on a high-density display.

## Interfaces

- **Reads:** the keyboard and mouse, through macroquad, in `Inputs::from_macroquad` only.
- **Calls:** `sim` to move the player, `render` to draw.
- **Writes:** `data::debug::set_debug_frame`, once per frame.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | The canvas size | canvas pixels |

## Edge cases

- **A long frame** moves the player by its whole length in one step. At 60 fps that is small; after a stall a fast body can pass through a tile.
- **The mouse over a black bar** has a position outside the canvas. It isn't clamped, so a widget at the edge doesn't light up.

## Deferred

None.

## Rationale

None.
