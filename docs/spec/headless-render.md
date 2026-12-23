# headless-render

## Summary

The headless mode runs the game from the command line with no player, and writes what happened: the state as text, or a frame as a PNG. It exists so agents and CI can see and check a change (rule 7 of [AGENTS.md](../../AGENTS.md)). **None of it is built yet.**

## Decisions

- The Workspace row in [decisions](../decisions.md#decisions).
- The Canvas row in [decisions](../decisions.md#decisions).

## Model

- **`Args`** (`game`, planned): the parsed command line, for the window and headless alike.
- **A scene** (planned): what the run starts from, a named test scene or a new instance ([debug-tools](debug-tools.md#test-scenes)).
- **A script** (planned): a replay's `Actions`, one entry per change ([debug-tools](debug-tools.md#replays)).
- **The state dump** (planned): the tick, and each creature's position, velocity and `is_grounded`.

## Behaviour

### Status

Update this table in the commit that builds each part.

| Part | Command (proposed) | Needs a display | Status |
| --- | --- | --- | --- |
| Check the assets | `cargo run -- --check assets` | no | [todo](../todo/data-asset-check.md) |
| Run the simulation | `cargo run -- --headless --test-scene NAME --ticks N` | no | [todo](../todo/headless-render-sim-run.md) |
| Save a frame | the same, with `--out PATH` | depends on [Q1](../decisions.md#q1-how-does-a-headless-run-get-its-frame) | [todo](../todo/headless-render-frame.md) |
| Play a script | the same, with `--script PATH` | no, unless with `--out` | [todo](../todo/debug-tools-replays.md) |
| Save a menu screen | `cargo run -- --headless --screen KEY --mouse X,Y --out PATH` | as a frame | [todo](../todo/headless-render-screens.md) |
| Draw the debug overlay | `--overlay` with `--out` | as a frame | [todo](../todo/debug-tools-overlay.md) |

### A run (planned)

1. The command line is parsed before any window exists. `#[macroquad::main]` opens the window before `main`'s body runs, so `main` becomes a plain function that calls `macroquad::Window::from_config` only when a window is wanted.
2. `data::assets::init` runs. A file that doesn't parse is a warning on stderr.
3. The scene is built, and stepped `--ticks` times with no clock: the same `sim` step as the window, with empty `Actions` or the script's.
4. The state dump goes to stdout. With `--out`, the last tick is also drawn on the canvas by the normal code and saved.

### Determinism (planned)

The same scene, ticks and script give the same dump on the same build. This needs the fixed tick, fixed seeds, and nothing in `sim` that reads the clock.

### Exit codes (planned)

| Code | Meaning |
| --- | --- |
| 0 | The run finished and its output was written |
| 1 | The assets, the scene, the window or a file failed. The message on stderr names which |
| 2 | Bad command line. The usage is printed |

## Interfaces

- **Reads:** the command line, the embedded assets, a script file.
- **Writes:** stdout for the result only, stderr for messages, and the PNG. Never a save.

## Tunables

Command-line defaults, set by the todos that build them.

## Edge cases

- **The start-up registry dump** is long and goes to stdout. A headless run leaves it out, so its output can be parsed.
- **A headless frame's time isn't a performance figure.**

## Deferred

- [Q1](../decisions.md#q1-how-does-a-headless-run-get-its-frame): how a frame is made.
- [Q2](../decisions.md#q2-what-is-the-tick-rate): the tick rate.
- [Q3](../decisions.md#q3-what-format-do-headless-runs-read-and-write): the format of dumps and scripts.

## Rationale

The state dump comes first because it needs no display and answers most questions about rules: did it land, did the wall stop it. A picture is for what only an eye can judge. The mode follows the one in the sibling project *A Tally of Those Who Died*.
