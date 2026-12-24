# debug-tools

## Summary

The debug tools are the scenes, replays, overlay and logs that show what the simulation is doing. Only the Period key's printout exists; the rest is planned.

## Decisions

- The Tick row in [decisions](../decisions.md#decisions).
- The Headless formats row in [decisions](../decisions.md#decisions).

## Model

- **The debug flag** (`data`): `debug_frame()`, true for the frame in which Period was pressed.
- **A test scene** (planned): a name, a small map and a starting position.
- **A replay** (planned): a version, a scene, a tick count, and `Actions` at the ticks where they change.

## Behaviour

### The debug printout

Period prints this frame's debug output to stdout: the player, window sizes, tooltip text, and the two slots of an item swap made in that frame.

### Test scenes

Planned ([debug-tools-test-scenes](../todo/debug-tools-test-scenes.md)). Small maps built for one question each, such as flat ground, a wall, a step and a gap. They are built in `sim`, so tests, the headless mode and the window share them.

### Replays

Planned ([debug-tools-replays](../todo/debug-tools-replays.md)). `--record` writes the input of a windowed run, and `--script` plays it back, in a window or headless. A replay is exact only on the build and assets it was recorded with.

### The overlay

Planned ([debug-tools-overlay](../todo/debug-tools-overlay.md)). Hitboxes, solid tiles near a body, velocity and the grounded state, drawn over the scene.

### The frame log

Planned ([debug-tools-frame-log](../todo/debug-tools-frame-log.md)). The mean and slowest frame times over a run.

## Interfaces

- **Reads:** the state `sim` holds.
- **Writes:** stdout, the canvas, and replay files. No tool changes the simulation: a run with the tools on ends as one with them off.

## Tunables

None.

## Edge cases

None.

## Deferred

None.

## Rationale

None.
