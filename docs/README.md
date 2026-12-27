# Contributor docs

Docs for contributors and agents: how the game works and why. Rules: [AGENTS.md](../AGENTS.md). New feature docs start from [_template.md](_template.md).

- **[vision.md](vision.md):** what the game is and what it should feel like. Read this first.
- **[decisions.md](decisions.md):** settled design decisions, and any open questions with a recommendation for each.
- **[spec/README.md](spec/README.md):** the systems spec, one file per system with its model, behaviour and interfaces. Read the part for a system before working on it.
- **[notes/](notes/):** design notes, the reasoning behind decisions and open questions, and the options considered. Not how the game works today: that is the spec.
  - [scale-and-movement](notes/scale-and-movement.md): the size of the tiles and the player, and how platforming fits slow combat.
  - [giants](notes/giants.md): large, clumsy enemies, fought a limb at a time.
  - [turning](notes/turning.md): from left to right without snapping.
- **[roadmap.md](roadmap.md):** the order of the open work, and what comes later.
- **[feature-map.md](feature-map.md):** every file and folder in the repo, grouped by feature. Start here to find where something lives.
- **`features/<feature-name>.md`:** one in-depth doc per feature.
- **[TODO.md](TODO.md):** open multi-step work, with the date added and progress. Each todo's plan lives in `todo/`; the workflow is in [todo/README.md](todo/README.md).

## Terms

Use these words consistently in code, docs and commits.

| Term | Meaning |
| --- | --- |
| block | The unit of length in `sim`: one tile is 1 x 1 blocks. y grows downward |
| canvas | The fixed 1920x1080 render target everything is drawn on, scaled to fit the window with black bars. Its unit is the canvas pixel; `TILE_SIZE` canvas pixels make a block. In code, a `Canvas` is a picture being drawn onto any texture, the window's included |
| instance | One playthrough: its creatures and worlds (`Instance`), made in the instance creator |
| creature | Anything with a body that moves by the rules of `sim`, the player included (`Creature`) |
| dummy | A creature with no mind, to fight in test scenes (`Dummy`) ([combat](spec/combat.md#the-dummy)) |
| world | A dimension of an instance (`World`); holds scenes |
| scene | One map of tiles (`Scene`, `SceneMap`). Only one is loaded at once |
| tile | One cell of a scene, `tiles[y][x]` |
| namespace | The first folder under `game/assets/` (`soulrend`, `test`, `utility`) and the part of a key before the colon |
| key | An asset's registry ID, `namespace:path` ([data](spec/data.md#keys)) |
| registry | A read-only map from key to parsed asset, filled once at start (`Registry<T>`) |
| params | The numbers that set how the game plays and how its text is laid out (`Params`), all in one file ([data](spec/data.md#the-params-file)) |
| palette | Named colours with brightness thresholds, used to colour greyscale sprites and tooltips |
| modular sprite | A texture baked at start from greyscale layers, each coloured by a palette |
| three-patch | A window skin made from a corner, a side and a center texture, rotated to fill a rectangle |
| screen | A data-driven menu (`UiScreenRegistryData`): a window and its widgets |
| kinematics | A creature's body: torso, head, and legs, arms and other limbs made of segments and joints |
| pose | How a creature holds its body: lean, hips, hands, weapon and, if it says so, feet. Written for one facing right, and mirrored for left ([kinematics](spec/kinematics.md#poses)) |
| move | Something a creature does with its weapon, in three phases: `startup`, `active` and `recovery`. It is a strike or a parry ([combat](spec/combat.md#moves)). For walking and falling, say walk, step or fall |
| moveset | What a creature can do with a weapon: its strikes, its parries and, if it has one, its stance ([combat](spec/combat.md#moves)) |
| stance | The pose for holding a weapon ready, outside a move and a duck. A moveset names it ([kinematics](spec/kinematics.md#poses)) |
| ledge | The top corner of a solid tile with air above and beside it. A creature with its hands free can catch one, hang from it and climb it (`Hold`) ([movement](spec/movement.md#a-ledge)). An edge is a weapon's |
| edge | The stretch of a weapon that hits (`WeaponType::edge`) ([combat](spec/combat.md#hits)). Where it is on the map is an `EdgePlace` |
| hit | What a strike does to a creature that its weapon's edge goes through, at most once in a swing (`Hit`) ([combat](spec/combat.md#hits)) |
| line | Where a strike comes in: high, mid or low (`Line`). A parry covers some of them ([combat](spec/combat.md#parries)) |
| parry | A move that stops a strike, by rules ([combat](spec/combat.md#parries)) |
| balance | How well a creature stands up to its pushes: it is steady, perturbed, stumbling, falling or getting up (`Balance`) ([combat](spec/combat.md#the-states)). A joint's `JointBalance` is something else |
| down | Of a creature that has fallen and isn't up yet (`Balance::is_down`). Its body is limp (`Limp`) until it gets up ([combat](spec/combat.md#falls)) |
| push | The speed that hits and swings have given a creature, in blocks per second, apart from its walk. It dies away ([combat](spec/combat.md#push)). A move's file gives it before it is divided by the creature's weight |
| tick | One fixed step of the simulation, a 60th of a second (`sim::step`). A frame runs none, one or several ([main-loop](spec/main-loop.md#the-tick)) |
| replay | A file with the `Actions` of a run, to play back. A script is a replay written by hand ([debug-tools](spec/debug-tools.md#replays)) |
| headless | Run from the command line with no player at the keyboard, for agents and CI ([headless-render](spec/headless-render.md)) |

## Feature index

One row per feature. Name = doc filename = CHANGELOG and commit prefix. Paths and details are in [feature-map.md](feature-map.md).

| Feature | Doc | Main path |
| --- | --- | --- |
| agent-commands | [features/agent-commands.md](features/agent-commands.md) | `AGENTS.md`, `CLAUDE.md`, `.claude/`, `.github/`, `game/scripts/check.sh` |
| architecture | [features/architecture.md](features/architecture.md) | `game/Cargo.toml`, `game/crates/`, `game/scripts/check-crate-graph.sh` |
| data | [features/data.md](features/data.md) | `game/crates/data/`, `game/assets/` |
| main-loop | [features/main-loop.md](features/main-loop.md) | `game/crates/game/src/app.rs`, `game/crates/game/src/frame.rs` |
| movement | [features/movement.md](features/movement.md) | `game/crates/sim/src/movement.rs`, `game/crates/sim/src/climb.rs` |
| world | [features/world.md](features/world.md) | `game/crates/sim/src/scene.rs`, `game/crates/sim/src/terrain/` |
| kinematics | [features/kinematics.md](features/kinematics.md) | `game/crates/sim/src/kinematics.rs`, `game/crates/data/src/kinematics.rs` |
| combat | [features/combat.md](features/combat.md) | `game/crates/sim/src/dummy.rs`, `game/crates/sim/src/combat.rs`, `game/crates/sim/src/balance.rs`, `game/crates/sim/src/fall.rs`, `game/crates/data/src/moves.rs` |
| items | [features/items.md](features/items.md) | `game/crates/data/src/items/`, `game/crates/sim/src/player/inventory.rs` |
| menus | [features/menus.md](features/menus.md) | `game/crates/game/src/menu/`, `game/crates/data/src/ui.rs` |
| rendering | [features/rendering.md](features/rendering.md) | `game/crates/render/` |
| headless-render | [features/headless-render.md](features/headless-render.md) | `game/crates/game/src/headless.rs`, `game/crates/game/src/args.rs` |
| debug-tools | [features/debug-tools.md](features/debug-tools.md) | `game/crates/sim/src/test_scenes.rs`, `game/crates/game/src/replay.rs`, `game/crates/render/src/overlay.rs`, `game/crates/game/src/frame_log.rs` |
