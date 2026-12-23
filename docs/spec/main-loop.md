# main-loop

## Summary

The main loop reads input, updates and draws the current game state on the canvas, and scales the canvas to the window. The game state says which screen is showing.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).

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

The simulation will step at a fixed rate, apart from drawing ([main-loop-fixed-tick](../todo/main-loop-fixed-tick.md)).

## Interfaces

- **Reads:** the keyboard and mouse, through macroquad.
- **Calls:** `sim` to move the player, `render` to draw.
- **Writes:** `data::debug::set_debug_frame`, once per frame.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `crates/data/src/consts.rs` | The canvas size | canvas pixels |

## Edge cases

- **A long frame** moves the player by its whole length in one step. At 60 fps that is small; after a stall a fast body can pass through a tile.
- **Creating an instance** panics until [kinematics-rework](../todo/kinematics-rework.md) lands, because `Player::new` looks up `soulrend:test`, which doesn't parse.

## Deferred

- The tick rate: [Q2](../decisions.md#q2-what-is-the-tick-rate).

## Rationale

None.
