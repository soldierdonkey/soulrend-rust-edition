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
- **`Inputs`** (`game`): `mouse_position` in canvas pixels, in the static `INPUT`.

## Behaviour

### Start

The window opens fullscreen. The order matters: `data::assets::init` parses the assets and returns the ones that failed, which are printed to stderr; then `render::sprites::init` makes the textures, which needs the graphics context. The registries' contents are then printed to stdout.

### The frame

1. Set the debug flag for this frame if Period was pressed, and update `INPUT`.
2. Point the camera at the canvas and run the current state, which updates and draws in one call.
3. Draw the canvas to the window, scaled to fit and centred, with black bars.

In game, step 2 is: read the keys into `Actions`, move the player by the frame time, draw the scene centred on the player, then the player.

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

[The wgpu rewrite](rendering.md#the-wgpu-rewrite-planned) replaces macroquad's window, keyboard and mouse with winit's. winit reports key and button events, so `game` keeps which are held and which were just pressed.

## Interfaces

- **Reads:** the keyboard and mouse, through macroquad.
- **Calls:** `sim` to move the player, `render` to draw.
- **Writes:** `data::debug::set_debug_frame`, once per frame.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | The canvas size | canvas pixels |

## Edge cases

- **A long frame** moves the player by its whole length in one step. At 60 fps that is small; after a stall a fast body can pass through a tile.
- **Creating an instance** panics until [kinematics-rework](../todo/kinematics-rework.md) lands, because `Player::new` looks up `soulrend:test`, which doesn't parse.

## Deferred

None.

## Rationale

None.
