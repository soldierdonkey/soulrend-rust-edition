# debug-tools

## Summary

The debug tools are the scenes, replays, overlay and logs that show what the simulation is doing. The Period key's printout and the test scenes exist; the rest is planned.

## Decisions

- The Tick row in [decisions](../decisions.md#decisions).
- The Headless formats row in [decisions](../decisions.md#decisions).

## Model

- **The debug flag** (`data`): `debug_frame()`, true for the frame in which Period was pressed.
- **`TestScene`** (`sim`): a name, the question it asks, a small map and the player's starting position.
- **A replay** (planned): a version, a scene, a tick count, and `Actions` at the ticks where they change.

## Behaviour

### The debug printout

Period prints this frame's debug output to stdout: the player, window sizes, tooltip text, and the two slots of an item swap made in that frame.

### Test scenes

Small maps built for one question each. They are in `sim`, so that tests, headless runs and the window share them.

`--test-scene NAME` starts in one: with `--headless` it is what the run steps ([headless-render](headless-render.md#a-run)), and without, the window opens in play with no menu first ([main-loop](main-loop.md#start)). An unknown name is a bad command line, and the message lists the scenes.

| Name | Question | Start |
| --- | --- | --- |
| `flat` | Does a body stay put, and how high and far does it jump? | (4, 6) |
| `wall` | Does a wall stop a walk? | (8, 6), 3 blocks from it |
| `step` | Does a step one block high stop a walk, and does a jump get onto it? | (6, 6), 3 blocks from it |
| `gap` | Does a jump clear a gap that a walk falls into? It is 5 blocks wide | (4, 6), 1 block from it |
| `ceiling` | Does a low roof cut a jump short? It is one block above the head | (9, 6), under it |
| `corner` | Does pushing a wall slow a fall, or count as ground? | (5, 1), in the air, touching a wall on its left |
| `edge` | What happens at the map's end? | (16, 6), 3 blocks from it |

The start is the top-left corner of the player's hitbox, in blocks. The maps are drawn in the code (`TEST_SCENES`): `#` is `test:grass`, which is solid, and `.` is `utility:air`. Apart from its scene and its start, the instance is [a new one](world.md#a-new-instance), and the scene's name is its `scene_id`.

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
