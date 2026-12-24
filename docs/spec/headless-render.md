# headless-render

## Summary

The headless mode runs the game from the command line with no player, and writes what happened: the state as text, or a frame as a PNG. It exists so agents and CI can see and check a change (rule 7 of [AGENTS.md](../../AGENTS.md)). What is built is in [the status table](#status). A frame can already be drawn with no window, though no command does it yet ([the frame](#the-frame-planned)).

## Decisions

- The Workspace row in [decisions](../decisions.md#decisions).
- The Headless frame and Headless formats rows in [decisions](../decisions.md#decisions).
- The Canvas row in [decisions](../decisions.md#decisions).

## Model

- **`Args`** (`game`): the parsed command line, for the window and headless alike.
- **A scene** (planned): what the run starts from, a named test scene or a new instance ([debug-tools](debug-tools.md#test-scenes)).
- **A script** (planned): a replay's `Actions`, one entry per change ([debug-tools](debug-tools.md#replays)).
- **The state dump** (planned): the tick, and each creature's position, velocity and `is_grounded`.

## Behaviour

### Status

Update this table in the commit that builds each part. Commands run from `game/`, and so do the relative paths in them.

| Part | Command (proposed) | Needs a display | Status |
| --- | --- | --- | --- |
| Check the assets | `cargo run -- --check assets` | no | built ([data](data.md#the-check)) |
| Run the simulation | `cargo run -- --headless --test-scene NAME --ticks N` | no | [todo](../todo/headless-render-sim-run.md) |
| Save a frame | the same, with `--out PATH` | no, but a graphics driver | [todo](../todo/headless-render-frame.md) |
| Play a script | the same, with `--script PATH` | no, unless with `--out` | [todo](../todo/debug-tools-replays.md) |
| Save a menu screen | `cargo run -- --headless --screen KEY --mouse X,Y --out PATH` | as a frame | [todo](../todo/headless-render-screens.md) |
| Draw the debug overlay | `--overlay` with `--out` | as a frame | [todo](../todo/debug-tools-overlay.md) |

### Checking the assets

`--check assets` prints each problem on a line of stdout: the key, the file, the problem, and the closest keys if one is missing. What it looks for is in [data](data.md#the-check). How many there are goes to stderr.

### A run (planned)

1. The command line is parsed before any window exists, and a headless run never opens one.
2. `data::assets::init` runs. A file that doesn't parse is a warning on stderr.
3. The scene is built, and stepped `--ticks` times with no clock: the same `sim` step as the window, with empty `Actions` or the script's.
4. The state dump goes to stdout. With `--out`, the last tick is also drawn on the canvas by the normal code and saved.

### Formats (planned)

Scripts, replays and state dumps are RON. With one dump per line, each line is a whole RON value.

### The digest

`Instance::digest` is a 64-bit hash of the state. It covers all of the player, inventory and limbs included, and each scene's `scene_id`, starts, size and tiles. It leaves out names and descriptions, and the tick, which a dump prints beside it.

Two runs that end in the same state have the same digest, on the same source, toolchain and system. It isn't for comparing across systems, whose `sin` and `acos` can differ in the last digit, or across a change to a state type, whose field names are part of what is hashed.

### The frame (planned)

`draw_frame` draws a state on the canvas with no window, by the same code as the player's frames ([main-loop](main-loop.md#interfaces)), and `Gpu::read` gives its pixels ([rendering](rendering.md#the-2d-layer)). Both are built, and tests use them. What is left is the command that calls them and saves the pixels as a PNG.

No window opens and no display is needed. It does need a graphics driver, which on a machine with no GPU, such as a CI runner, can be a software one.

### Determinism (planned)

The same scene, ticks and script give the same dump on the same build. This needs the fixed tick, which is built ([main-loop](main-loop.md#the-tick)), fixed seeds, and nothing in `sim` that reads the clock.

### Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The run finished and its output was written, or the check found no problem |
| 1 | The check found a problem. Or the assets, the scene, the window, the graphics device or a file failed: the message on stderr names which |
| 2 | Bad command line. What is wrong and the usage go to stderr |

## Interfaces

- **Reads:** the command line, the embedded assets, a script file.
- **Writes:** stdout for the result only, stderr for messages, and the PNG. Never a save.

## Tunables

Command-line defaults, set by the todos that build them.

## Edge cases

- **The start-up registry dump** is long and goes to stdout. A headless run leaves it out, so its output can be parsed.
- **A headless frame's time isn't a performance figure.**

## Deferred

None.

## Rationale

The state dump comes first because it needs no display and answers most questions about rules: did it land, did the wall stop it. A picture is for what only an eye can judge. The mode follows the one in the sibling project *A Tally of Those Who Died*.
