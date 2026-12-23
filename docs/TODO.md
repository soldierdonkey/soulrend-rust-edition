# TODO

Open multi-step work, in the order to do it ([roadmap.md](roadmap.md) says why). One row per todo; details live in its file under [todo/](todo/). How to add, update and close todos: [todo/README.md](todo/README.md).

Progress = done steps / total steps in the todo file (rough).

| Todo | Added | Progress | File |
| --- | --- | --- | --- |
| kinematics rework: finish the segment-and-joint kinematics, so the player is drawn. Creating an instance works; the rest comes after the wgpu rewrite | 2026-12-22 | 6/13 | [todo/kinematics-rework.md](todo/kinematics-rework.md) |
| rendering wgpu: replace macroquad with wgpu and winit, looking the same, so a frame can be drawn with no window. Between the two parts of the kinematics rework | 2026-12-22 | 11/15 | [todo/rendering-wgpu.md](todo/rendering-wgpu.md) |
| Headless tools: `--check assets` reports every asset that doesn't parse or points at something missing | 2026-12-22 | 0/8 | [todo/data-asset-check.md](todo/data-asset-check.md) |
| Headless tools: the simulation steps at a fixed tick, apart from input and drawing, so a run can be repeated | 2026-12-22 | 1/10 | [todo/main-loop-fixed-tick.md](todo/main-loop-fixed-tick.md) |
| Headless tools: `--headless --ticks N` runs the simulation with no window and prints the state | 2026-12-22 | 1/11 | [todo/headless-render-sim-run.md](todo/headless-render-sim-run.md) |
| Headless tools: small named test scenes, shared by tests, headless runs and the window | 2026-12-22 | 0/7 | [todo/debug-tools-test-scenes.md](todo/debug-tools-test-scenes.md) |
| Headless tools: `--out PATH` saves the last tick's frame as a PNG an agent can read | 2026-12-22 | 2/10 | [todo/headless-render-frame.md](todo/headless-render-frame.md) |
| Headless tools: record the player's input, and play it back in a window or headless | 2026-12-22 | 1/9 | [todo/debug-tools-replays.md](todo/debug-tools-replays.md) |
| Headless tools: `--screen KEY` saves any menu screen as a PNG, with the mouse where you say | 2026-12-22 | 1/9 | [todo/headless-render-screens.md](todo/headless-render-screens.md) |
| Headless tools: an overlay of hitboxes and collision state, in a window or a PNG | 2026-12-22 | 0/7 | [todo/debug-tools-overlay.md](todo/debug-tools-overlay.md) |
| Headless tools: log the frame time, so a slowdown is measured | 2026-12-22 | 0/7 | [todo/debug-tools-frame-log.md](todo/debug-tools-frame-log.md) |
| Headless tools: the rules, the skills and CI use them | 2026-12-22 | 0/7 | [todo/general-headless-workflow.md](todo/general-headless-workflow.md) |
| data params-file: movement, terrain and size numbers move from code to one data file | 2026-12-22 | 0/7 | [todo/data-params-file.md](todo/data-params-file.md) |

<!--
Row template (copy below the header row):
| <one-line summary> | YYYY-MM-DD | 0/N | [todo/<feature-name>-<slug>.md](todo/<feature-name>-<slug>.md) |
-->
