# Decisions

Settled design decisions, one row each, and the open questions still to settle. To settle them, run `/resolve docs/decisions.md`.

## Decisions

Collected on 2026-12-22 from the old readme and the code, except where a row says otherwise. Change them here if the plan changes, and update the docs they point to.

A row says only what was chosen, and links the spec section. The details go in the spec, and a change updates the row and the spec in the same commit.

| Topic | Decision |
| --- | --- |
| Genre | A 2D side-view roguelite soulslike RPG ([vision](vision.md)) |
| Multiplayer | None |
| Engine | Rust on macroquad |
| Workspace | Four crates, `data`, `sim`, `render` and `game`; `data` and `sim` never depend on macroquad (2026-12-22) ([architecture](spec/architecture.md#crate-graph)) |
| Units | One block is 1.0; y grows downward ([movement](spec/movement.md#model)) |
| Canvas | A fixed 1920x1080 canvas scaled to the window with black bars ([rendering](spec/rendering.md#the-canvas)) |
| Camera | Centred on any given point, not necessarily the player, and clamped to the map ([rendering](spec/rendering.md#the-camera)) |
| Physics | Kinematic axis-aligned boxes against solid tiles. Entities don't push entities ([movement](spec/movement.md#collision)) |
| Fluids | Planned, and completely static |
| World | Installation > instance > world (dimension) > scene > tiles; one scene loaded at once; tiles can't be destroyed ([world](spec/world.md#model)) |
| Generation | Noise for now; a structure-based system later ([world](spec/world.md#generation)) |
| Content | JSON under `assets/`, embedded in the binary, keyed `namespace:path` ([data](spec/data.md#keys)) |
| Inventory | 9 hotbar slots, 18 inventory slots, 4 armour slots and the mouse slot ([items](spec/items.md#the-inventory)) |

## Open questions

Each question has a recommendation. None is settled until the owner answers it.

### Q1: How does a headless run get its frame?

macroquad can't draw without a window: miniquad makes its graphics context with one, and its `Conf` has no hidden-window option.

- **A. A small real window (recommended).** The run opens a small window, draws the canvas with the normal code, saves the canvas as a PNG and exits. The PNG is exactly what the player sees, at 1920x1080 whatever the window's size. It needs a logged-in display, or a virtual one such as Xvfb on Linux CI.
- **B. A software renderer.** A second drawing backend that writes pixels on the CPU. It needs no display, but it is a second renderer to keep in step with the first, and the frame isn't the player's frame.
- **C. Patch miniquad** to make an offscreen context. It is the true answer and the most work, on a fork that has to be kept up.

Blocks: [headless-render-frame](todo/headless-render-frame.md), and through it [headless-render-screens](todo/headless-render-screens.md). A was tried by hand in the restructure, comparing frames before and after, and it worked on macOS.

### Q2: What is the tick rate?

The simulation steps by the frame time today, so a run can't be repeated. A fixed tick needs a rate.

- **60 Hz (recommended):** one tick per frame on most displays, and enough for these speeds. A body falling at 60 blocks a second still moves only one block a tick.
- **120 Hz:** half the input delay, twice the work.

Blocks: [main-loop-fixed-tick](todo/main-loop-fixed-tick.md).

### Q3: What format do headless runs read and write?

- **JSON (recommended):** replays, scenes and state dumps use `serde_json`, already in the workspace, and any script can read them.
- **RON:** closer to Rust's types, but a new dependency.

Blocks: [headless-render-sim-run](todo/headless-render-sim-run.md), [debug-tools-replays](todo/debug-tools-replays.md).

### Q4: What is the kinematics format?

`assets/soulrend/kinematics/test.json` has the old format, one file with `body`, `head` and `limbs`. The types in `crates/data/src/kinematics.rs` want the new one, with separate files for the torso, leg set, arm pairs, limbs, segments and joints. The new types are the direction the last commits took, so the recommendation is to finish them and write the new files. The owner knows whether the design is settled.

Blocks: [kinematics-rework](todo/kinematics-rework.md).
