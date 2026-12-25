# TODO

Open multi-step work, in the order to do it ([roadmap.md](roadmap.md) says why). One row per todo; details live in its file under [todo/](todo/). How to add, update and close todos: [todo/README.md](todo/README.md).

Progress = done steps / total steps in the todo file (rough).

| Todo | Added | Progress | File |
| --- | --- | --- | --- |
| Headless tools: the simulation steps at a fixed tick, apart from input and drawing, so a run can be repeated | 2026-12-22 | 10/11 | [todo/main-loop-fixed-tick.md](todo/main-loop-fixed-tick.md) |
| Headless tools: `--out PATH` saves the last tick's frame as a PNG an agent can read | 2026-12-22 | 9/10 | [todo/headless-render-frame.md](todo/headless-render-frame.md) |
| Headless tools: record the player's input, and play it back in a window or headless | 2026-12-22 | 9/10 | [todo/debug-tools-replays.md](todo/debug-tools-replays.md) |
| Headless tools: an overlay of hitboxes and collision state, in a window or a PNG | 2026-12-22 | 8/9 | [todo/debug-tools-overlay.md](todo/debug-tools-overlay.md) |
| Headless tools: log the frame time, so a slowdown is measured | 2026-12-22 | 7/8 | [todo/debug-tools-frame-log.md](todo/debug-tools-frame-log.md) |
| Headless tools: the rules, the skills and CI use them | 2026-12-22 | 6/7 | [todo/general-headless-workflow.md](todo/general-headless-workflow.md) |
| Movement: a body moving slowly beside a tile could snap to its far side, up to 3 blocks away | 2026-12-23 | 6/7 | [todo/movement-snap-to-far-side.md](todo/movement-snap-to-far-side.md) |
| Menus: E opens the inventory, and Escape closes it | 2026-12-24 | 0/5 | [todo/menus-inventory-key.md](todo/menus-inventory-key.md) |

<!--
Row template (copy below the header row):
| <one-line summary> | YYYY-MM-DD | 0/N | [todo/<feature-name>-<slug>.md](todo/<feature-name>-<slug>.md) |
-->
