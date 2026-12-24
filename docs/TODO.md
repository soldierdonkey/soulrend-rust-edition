# TODO

Open multi-step work, in the order to do it ([roadmap.md](roadmap.md) says why). One row per todo; details live in its file under [todo/](todo/). How to add, update and close todos: [todo/README.md](todo/README.md).

Progress = done steps / total steps in the todo file (rough).

| Todo | Added | Progress | File |
| --- | --- | --- | --- |
| Headless tools: the simulation steps at a fixed tick, apart from input and drawing, so a run can be repeated | 2026-12-22 | 10/11 | [todo/main-loop-fixed-tick.md](todo/main-loop-fixed-tick.md) |
| Headless tools: `--out PATH` saves the last tick's frame as a PNG an agent can read | 2026-12-22 | 9/10 | [todo/headless-render-frame.md](todo/headless-render-frame.md) |
| Headless tools: record the player's input, and play it back in a window or headless | 2026-12-22 | 7/10 | [todo/debug-tools-replays.md](todo/debug-tools-replays.md) |
| Headless tools: `--screen KEY` saves any menu screen as a PNG, with the mouse where you say | 2026-12-22 | 1/10 | [todo/headless-render-screens.md](todo/headless-render-screens.md) |
| Headless tools: an overlay of hitboxes and collision state, in a window or a PNG | 2026-12-22 | 0/7 | [todo/debug-tools-overlay.md](todo/debug-tools-overlay.md) |
| Headless tools: log the frame time, so a slowdown is measured | 2026-12-22 | 1/7 | [todo/debug-tools-frame-log.md](todo/debug-tools-frame-log.md) |
| Headless tools: the rules, the skills and CI use them | 2026-12-22 | 1/7 | [todo/general-headless-workflow.md](todo/general-headless-workflow.md) |
| Movement: a body moving slowly beside a tile can snap to its far side, up to 3 blocks away | 2026-12-23 | 0/6 | [todo/movement-snap-to-far-side.md](todo/movement-snap-to-far-side.md) |
| data params-file: movement, terrain and size numbers move from code to one data file | 2026-12-22 | 0/7 | [todo/data-params-file.md](todo/data-params-file.md) |

<!--
Row template (copy below the header row):
| <one-line summary> | YYYY-MM-DD | 0/N | [todo/<feature-name>-<slug>.md](todo/<feature-name>-<slug>.md) |
-->
