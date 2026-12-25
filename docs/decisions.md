# Decisions

Settled design decisions, one row each, and the open questions still to settle. To settle them, run `/resolve docs/decisions.md`.

## Decisions

Collected on 2026-12-22 from the old readme and the code, except where a row says otherwise. Change them here if the plan changes, and update the docs they point to.

A row says only what was chosen, and links the spec section. The details go in the spec, and a change updates the row and the spec in the same commit.

| Topic | Decision |
| --- | --- |
| Genre | A 2D side-view roguelite soulslike RPG ([vision](vision.md)) |
| Multiplayer | None |
| Engine | Rust, drawing with wgpu (2026-12-22) ([rendering](spec/rendering.md#the-graphics-device)) |
| Workspace | Four crates, `data`, `sim`, `render` and `game`; `data` and `sim` never depend on the graphics or window libraries (2026-12-22) ([architecture](spec/architecture.md#crate-graph)) |
| Units | One block is 1.0; y grows downward ([movement](spec/movement.md#model)) |
| Canvas | A fixed 1920x1080 canvas scaled to the window with black bars ([rendering](spec/rendering.md#the-canvas)) |
| Camera | Centred on any given point, not necessarily the player, and clamped to the map ([rendering](spec/rendering.md#the-camera)) |
| Physics | Kinematic axis-aligned boxes against solid tiles. Entities don't push entities ([movement](spec/movement.md#collision)). Planned: a hit pushes a creature, and a fallen body is simulated ([todo](todo/general-first-fight.md#decisions)) |
| Fluids | Planned, and completely static |
| World | Installation > instance > world (dimension) > scene > tiles; one scene loaded at once; tiles can't be destroyed ([world](spec/world.md#model)) |
| Generation | Noise for now; a structure-based system later ([world](spec/world.md#generation)) |
| Content | Data files under `game/assets/`, embedded in the binary, keyed `namespace:path` ([data](spec/data.md#keys)) |
| Content format | RON. New files are RON, and an old JSON file is converted when it is next edited (2026-12-22) ([data](spec/data.md#from-json-to-ron)) |
| Inventory | 9 hotbar slots, 18 inventory slots, 4 armour slots and the mouse slot ([items](spec/items.md#the-inventory)) |
| Menus | Every menu is a screen in a data file. Screens are a stack, in play and outside it: opening one puts it on top, and going back shows the one below (2026-12-25) ([menus](spec/menus.md#the-stack)) |
| Screens over play | E opens the inventory. The world keeps running, the keys for the player are ignored, and Escape closes the screen before it leaves the instance (2026-12-24) ([menus](spec/menus.md#a-screen-over-play)) |
| Tick | The simulation steps at a fixed 60 Hz (2026-12-22) ([main-loop](spec/main-loop.md#the-tick)) |
| Frame time | A target for the slowest 1% of frames and for the game's own work, measured only when the owner agrees to the run (2026-12-24) ([debug-tools](spec/debug-tools.md#the-target)) |
| 2D drawing | Our own small 2D layer in `render`, on wgpu (2026-12-22) ([rendering](spec/rendering.md#the-2d-layer)) |
| Window and input | winit (2026-12-22) ([main-loop](spec/main-loop.md#window-and-input)) |
| Text | fontdue makes the letters, and our 2D layer draws them (2026-12-22) ([rendering](spec/rendering.md#the-font)) |
| Graphics backends | Metal on macOS, Vulkan, and DirectX 12 on Windows (2026-12-23) ([rendering](spec/rendering.md#the-graphics-device)) |
| Window resolution | The display's physical pixels (2026-12-23) ([main-loop](spec/main-loop.md#window-and-input)) |
| Window colours on macOS | Not converted to sRGB, so as vivid as before wgpu (2026-12-23) ([rendering](spec/rendering.md#the-window)) |
| Rewrite order | The wgpu rewrite comes after the kinematics asset files, once creating an instance works, and before limbs are solved or drawn (2026-12-22) ([roadmap](roadmap.md)) |
| Headless frame | Drawn by wgpu to an offscreen texture, with no window (2026-12-22) ([headless-render](spec/headless-render.md#the-frame)) |
| Headless formats | Replays, scripts and state dumps are RON (2026-12-22) ([headless-render](spec/headless-render.md#formats)) |
| Kinematics format | A body, torso, head (optional), leg set, arm pair, limb, segment and joint are each their own file, linked by key (2026-12-22) ([kinematics](spec/kinematics.md#the-files)) |
| Body sizes | In blocks (2026-12-22) ([kinematics](spec/kinematics.md#the-files)) |
| Held weapon | Set on the creature, not in its body's files (2026-12-22) ([kinematics](spec/kinematics.md#the-files)) |
| Player's size | A hitbox 1 block wide and 2 tall (2026-12-23) ([kinematics](spec/kinematics.md#the-files)) |

## Open questions

None. Give a new question the next free number, Q10, and a recommendation. It isn't settled until the owner answers it.

## Notes

- 2026-12-22: Kinematics format (was Q4). Considered separate files linked by key, the same parts by key or inline, and going back to the old single file. Separate files won: the types and registries already exist, and parts can be shared between creatures. Inline parts can be added later without changing any file.
- 2026-12-22: Tick (was Q2). Considered 60 Hz and 120 Hz. 60 Hz won: combat is deliberate, so timing windows are many ticks long, and it leaves more room for many complex enemies. 120 Hz would halve the input delay for twice the work.
- 2026-12-22: Engine and Headless frame (was Q1). Considered a small real macroquad window, a software renderer and a patched miniquad. The owner chose a fourth: rewrite rendering in wgpu, a large change. wgpu can draw with no window, so the headless frame comes from the same code as the player's.
- 2026-12-22: Rewrite order (was Q5). Considered the rewrite first, partway through the kinematics rework, and just before headless frames. Partway won: the whole game can be compared before and after, and limb drawing is written once.
- 2026-12-22: 2D drawing (was Q7). Considered our own small layer, a vector library such as Vello, and a framework such as ggez. Our own won: the game draws only sprites, rectangles, lines and text, and the window and headless frames are sure to share one path.
- 2026-12-22: Headless formats and Content (was Q3). Considered JSON, RON, and JSON out with RON in, for headless files. The owner chose RON, and extended it to a large change: all JSON moves to RON over time, so the project ends with one format.
