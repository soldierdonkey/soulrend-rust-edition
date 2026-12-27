# Feature map

Every file and folder in this repo, grouped by feature. Each feature name below (kebab-case) is used for its doc (`docs/features/<feature-name>.md`), its CHANGELOG entries and its commit prefix. See [AGENTS.md](../AGENTS.md).

Paths are repo-relative. **(planned)** marks paths that don't exist yet. Remove the mark in the commit that creates the path.

## Repo and docs

| Feature | Path | What it does |
| --- | --- | --- |
| agent-commands | `AGENTS.md`, `CLAUDE.md` | Contributor rules; `CLAUDE.md` imports them for Claude Code |
| agent-commands | `.claude/commands/resolve.md` | `/resolve <plan file>`: settle a plan's open questions |
| agent-commands | `.claude/skills/bulk-todo/SKILL.md` | `/bulk-todo <todos>`: clear several todos with sub-agents |
| agent-commands | `.claude/skills/detailed-complete/SKILL.md` | `/detailed-complete <todo>`: complete one todo step by step with sub-agents |
| agent-commands | `.github/workflows/checks.yml` | Runs `check.sh --no-graphics` on Linux, for every push to `master` |
| readme | `README.md` | What the project is, its status, how to run it and the workflow |
| changelog | `CHANGELOG.md` | Changes a player would notice, newest first |
| — | `.gitignore` | The paths git ignores |
| — | `docs/README.md` | Docs index, terms and feature index |
| — | `docs/vision.md`, `docs/decisions.md`, `docs/roadmap.md` | What the game is; decisions and open questions; the order of the work |
| — | `docs/feature-map.md` | This file |
| — | `docs/_template.md`, `docs/features/` | The feature doc template, and one doc per feature |
| — | `docs/spec/` | The systems spec: its index, its template and one file per system |
| — | `docs/notes/scale-and-movement.md`, `docs/notes/giants.md`, `docs/notes/turning.md` | Design notes: the reasoning behind decisions and open questions |
| — | `docs/TODO.md`, `docs/todo/` | The todo index; the workflow, the template and one file per open todo |

## Code and assets

| Feature | Path | What it does |
| --- | --- | --- |
| architecture | `game/Cargo.toml` | The virtual workspace, the shared dependency versions, the shared lints |
| architecture | `game/Cargo.lock` | The resolved versions |
| architecture | `game/rust-toolchain.toml` | The pinned toolchain, with clippy and rustfmt |
| architecture | `game/scripts/check-crate-graph.sh` | Checks the crate graph's rules with `cargo tree` |
| agent-commands | `game/scripts/check.sh` | Runs every check in rule 7 of `AGENTS.md`, and says which failed |
| architecture | `game/crates/data/Cargo.toml`, `game/crates/sim/Cargo.toml`, `game/crates/render/Cargo.toml`, `game/crates/game/Cargo.toml` | Each crate's manifest |
| architecture | `game/crates/data/src/lib.rs`, `game/crates/sim/src/lib.rs`, `game/crates/render/src/lib.rs` | Each library's module list |
| data | `game/crates/data/src/assets.rs` | The embedded folder, keys, `declare_registries!`, `init`, and the tests |
| data | `game/crates/data/build.rs` | Rebuilds the crate when an asset file is added, changed or removed |
| data | `game/crates/data/src/assets/registry.rs` | `Registry<T>` |
| data | `game/crates/data/src/debug.rs` | `global_panic!` and the debug flag |
| data | `game/crates/data/src/levenshtein.rs`, `game/crates/data/src/levenshtein/tests.rs` | The distance and the closest keys behind "Did you mean", and their tests |
| data | `game/crates/data/src/check.rs`, `game/crates/data/src/check/tests.rs` | `check_assets`, every problem in the asset files, and its tests |
| data | `game/crates/data/src/consts.rs` | Sizes that more than one crate uses and that aren't free to change |
| data | `game/crates/data/src/params.rs`, `game/crates/data/src/params/tests.rs` | `Params`, the numbers in the params file, and its tests |
| data | `game/assets/config/params.ron` | The params file: the game's own values |
| data | `game/crates/data/test_values/params.ron` | Fixed values for tests |
| data | `game/assets/` | The content; each kind belongs to the feature that uses it |
| main-loop | `game/crates/game/src/main.rs` | Start-up, by the command line, and the exit code |
| main-loop | `game/crates/game/src/app.rs` | The window, through winit: when to draw a frame, its events, closing |
| main-loop | `game/crates/game/src/frame.rs` | One frame of any state on the canvas, and the canvas on the window |
| main-loop | `game/crates/game/src/input_state.rs` | winit's keyboard and mouse events into an `Inputs` for each frame |
| main-loop | `game/crates/game/src/config.rs` | The window's settings |
| main-loop | `game/crates/data/src/key.rs` | `Key`, the keys the game uses |
| main-loop | `game/crates/game/src/runtime.rs` | `Runtime`, `Inputs`, `key_from_code`, and where the canvas sits in the window |
| main-loop | `game/crates/game/src/state.rs` | `GameState` and `InGameState` |
| main-loop | `game/crates/game/src/in_game.rs` | A frame of play: reading input, E for the inventory included, advancing, drawing |
| main-loop | `game/crates/game/src/tick_clock.rs` | `TickClock`: frame times into ticks |
| main-loop | `game/crates/sim/src/step.rs`, `game/crates/sim/src/step/tests.rs` | `sim::step`, one tick of the simulation, and its tests |
| main-loop | `game/crates/game/src/controls.rs` | `Inputs` into `Actions` |
| main-loop | `game/crates/game/src/app/tests.rs`, `game/crates/game/src/frame/tests.rs`, `game/crates/game/src/in_game/tests.rs`, `game/crates/game/src/tick_clock/tests.rs`, `game/crates/game/src/input_state/tests.rs`, `game/crates/game/src/runtime/tests.rs`, `game/crates/game/src/controls/tests.rs` | Their tests |
| movement | `game/crates/sim/src/movement.rs` | `Movement`: a step and its collisions |
| movement | `game/crates/sim/src/climb.rs`, `game/crates/sim/src/climb/tests.rs` | `Hold` and `Climb`: ledges, and their tests |
| movement | `game/crates/sim/src/movement/tests.rs` | Its tests |
| movement | `game/crates/sim/src/rect.rs` | `Rect` |
| movement | `game/crates/sim/src/rect/tests.rs` | Its tests |
| movement | `game/crates/sim/src/creature.rs` | `Creature`, what every creature has: name, `Actions`, `hp`, stamina, movement, kinematics, facing, move, balance and place |
| movement | `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/actions.rs`, `game/crates/sim/src/player/attributes.rs`, `game/crates/sim/src/player/stats.rs` | `Player`, its `Actions`, `Attributes` and `Stats` |
| movement | `game/crates/sim/src/player/tests.rs` | Its tests |
| movement | `game/crates/sim/src/helper.rs`, `game/crates/sim/src/helper/approach.rs`, `game/crates/sim/src/helper/direction.rs`, `game/crates/sim/src/helper/sum.rs` | `Vec2` for serde, `approach`, `Direction`, and `sum_in_order`, a sum that the order of its numbers doesn't change |
| world | `game/crates/sim/src/instance.rs`, `game/crates/sim/src/instance/tests.rs` | `Instance`, the simulation's whole state, what a new one holds, and its tests |
| world | `game/crates/sim/src/environment.rs`, `game/crates/sim/src/world.rs` | `Environment` and `World` |
| world | `game/crates/sim/src/scene.rs` | `Scene` and `SceneMap`, with collision for any box |
| movement | `game/crates/sim/src/scene/tests.rs` | Which tiles a collision looks at |
| world | `game/crates/sim/src/tile.rs` | `Tile` and `TileData` |
| world | `game/crates/sim/src/terrain.rs`, `game/crates/sim/src/terrain/hills.rs`, `game/crates/sim/src/terrain/hills/tests.rs` | `generate_hills`, and its tests |
| world | `game/crates/data/src/tiles.rs` | `TileType` and `TileRegistryData` |
| world | `game/assets/test/tiles/`, `game/assets/utility/tiles/` | The tiles |
| kinematics | `game/crates/data/src/kinematics.rs`, `game/crates/data/src/kinematics/tests.rs` | The registry types and their tests |
| kinematics | `game/crates/data/src/poses.rs`, `game/crates/data/src/poses/tests.rs` | `PoseRegistryData`, the format of a pose, and its tests |
| kinematics | `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/kinematics/tests.rs` | The per-creature state, the limb solver, the walk, and their tests |
| kinematics | `game/crates/sim/src/kinematics/pose.rs`, `game/crates/sim/src/kinematics/pose/tests.rs` | A creature's pose, the blend from one to another, and their tests |
| kinematics | `game/crates/sim/src/kinematics/turn.rs`, `game/crates/sim/src/kinematics/turn/tests.rs` | How far each part of a body has turned to its facing, and their tests |
| kinematics | `game/crates/sim/src/kinematics/footing.rs`, `game/crates/sim/src/kinematics/footing/tests.rs` | The steps that catch a push, and their tests |
| kinematics | `game/crates/sim/src/kinematics/parts.rs`, `game/crates/sim/src/kinematics/parts/tests.rs` | Where every part of a body and its weapon is, for drawing and for hits, and its tests |
| kinematics | `game/crates/sim/src/creature/tests.rs` | A whole creature's walk, facing, arms and moves |
| kinematics | `game/assets/soulrend/kinematics/`, `game/assets/soulrend/torso/`, `game/assets/soulrend/head/`, `game/assets/soulrend/legs/`, `game/assets/soulrend/arms/`, `game/assets/soulrend/limbs/`, `game/assets/soulrend/segments/`, `game/assets/soulrend/joints/` | The player's body and its parts |
| kinematics | `game/assets/soulrend/poses/` | Poses |
| kinematics | `game/assets/test/limbs/` | Limb textures |
| combat | `game/crates/sim/src/dummy.rs`, `game/crates/sim/src/dummy/tests.rs` | `Dummy`, a creature with no mind, how a scene's starts, and its tests |
| combat | `game/crates/data/src/moves.rs`, `game/crates/data/src/moves/tests.rs` | The types of a move's and a moveset's file, and their tests |
| combat | `game/crates/sim/src/combat.rs`, `game/crates/sim/src/combat/tests.rs` | Moves in play, what a strike hits, what a parry stops, and their tests |
| combat | `game/crates/sim/src/combat/sweep.rs`, `game/crates/sim/src/combat/sweep/tests.rs` | Which part of a body a moving edge meets first, and its tests |
| combat | `game/crates/sim/src/balance.rs`, `game/crates/sim/src/balance/tests.rs` | `push` and the states of balance, and their tests |
| combat | `game/crates/sim/src/fall.rs`, `game/crates/sim/src/fall/tests.rs` | The limp body of a fall, where it can get up, and their tests |
| combat | `game/assets/soulrend/movesets/`, `game/assets/soulrend/moves/` | Movesets and moves |
| items | `game/crates/data/src/items.rs` | `ItemRegistryData` and `ItemType` |
| items | `game/crates/data/src/items/affixes.rs`, `game/crates/data/src/items/armor.rs`, `game/crates/data/src/items/rarity.rs`, `game/crates/data/src/items/weapons.rs` | Affixes, armour, rarity, and weapons |
| items | `game/crates/sim/src/item.rs` | `Item`, one held item |
| items | `game/crates/sim/src/player/inventory.rs` | `Inventory`, slot swaps, the picked slot and the weapon in it |
| items | `game/crates/game/src/tooltip.rs` | The tooltip's text and drawing |
| items | `game/assets/test/items/` | The test items |
| menus | `game/crates/data/src/ui.rs`, `game/crates/data/src/ui/tests.rs` | The types a screen's data file parses into, `UiAction` and `SlotBinding`, and their tests |
| menus | `game/crates/game/src/menu.rs` | The module list |
| menus | `game/crates/game/src/menu/screen.rs` | `update_screen`: a frame of the screen on top, and carrying out actions |
| menus | `game/crates/game/src/menu/layout.rs`, `game/crates/game/src/menu/layout/tests.rs` | `layout`: where everything on a screen goes, and its tests |
| menus | `game/crates/game/src/menu/interact.rs`, `game/crates/game/src/menu/interact/tests.rs` | `interact`: what the mouse is on and what a click does, and its tests |
| menus | `game/crates/game/src/menu/widget.rs` | Drawing what is on a screen |
| menus | `game/crates/game/src/menu/prompt.rs` | `draw_prompt`: the red line of play |
| menus | `game/crates/game/src/menu/bars.rs`, `game/crates/game/src/menu/bars/tests.rs` | `draw_bars`: the player's `hp` and stamina in play, and its tests |
| menus | `game/crates/game/src/menu/hotbar.rs`, `game/crates/game/src/menu/hotbar/tests.rs` | `draw_hotbar`: the hotbar of play, and its tests |
| menus | `game/assets/soulrend/gui/`, `game/assets/menu/` | Screens and button textures |
| rendering | `game/crates/render/src/sprites.rs` | Textures from the PNGs, baked modular sprites |
| rendering | `game/crates/render/src/sprites/tests.rs` | Its tests |
| rendering | `game/crates/render/src/scene.rs` | `draw_scene`: the tiles in view, and where the map is on the canvas |
| rendering | `game/crates/render/src/creature.rs` | `draw_creature`: a creature's body and its weapon |
| rendering | `game/crates/render/src/creature/tests.rs` | Its tests |
| rendering | `game/crates/render/src/threepatch.rs` | `draw_3_patch_window` |
| rendering | `game/crates/render/src/threepatch/tests.rs` | Its tests |
| rendering | `game/crates/render/src/rich_text.rs` | `draw_rich_text` |
| rendering | `game/crates/render/src/rich_text/tests.rs` | Its tests |
| rendering | `game/crates/render/src/text.rs` | `draw_line_of_text` and `measure_line_of_text` |
| rendering | `game/crates/render/src/font.rs` | `Font`, the game's one font, and measuring text |
| rendering | `game/crates/render/src/font/tests.rs` | Its tests |
| rendering | `game/crates/render/src/letters.rs` | `Letters`, the textures that hold each letter once per size |
| rendering | `game/crates/render/src/letters/tests.rs` | Its tests |
| rendering | `game/crates/render/src/gpu.rs` | `Gpu`, the wgpu device and queue, reading a texture back, and `GpuError` |
| rendering | `game/crates/render/src/gpu/tests.rs` | Its tests |
| rendering | `game/crates/render/src/window_surface.rs` | `WindowSurface`, the part of a window that is drawn on |
| rendering | `game/crates/render/src/window_surface/tests.rs` | Its tests |
| rendering | `game/crates/render/src/canvas.rs` | `Canvas`, the 2D layer: sprites, rectangles, lines and text |
| rendering | `game/crates/render/src/canvas.wgsl` | Its shader |
| rendering | `game/crates/render/src/canvas/tests.rs` | Its tests |
| rendering | `game/crates/render/src/painter.rs` | `Painter`, what every `Canvas` draws with, and `Sprite` |
| rendering | `game/crates/render/src/pixels.rs` | `Pixels`, an image in memory: from a PNG or a texture, and into a PNG |
| rendering | `game/crates/render/src/pixels/tests.rs` | Its tests |
| rendering | `game/crates/render/src/color.rs` | `Color`, its constants, and its bytes |
| rendering | `game/crates/render/src/color/tests.rs` | Its tests |
| rendering | `game/crates/render/src/hex_to_color.rs` | A hex number into a `Color` |
| rendering | `game/crates/data/src/palette.rs` | `Palette`, `HexColor` and `ModularSprite` |
| rendering | `game/assets/soulrend/palettes/`, `game/assets/soulrend/window/`, `game/assets/config/`, `game/assets/entity/` | Palettes, window skins, the font, an unused player sprite |
| headless-render | `game/crates/game/src/args.rs`, `game/crates/game/src/args/tests.rs` | `Args`, the parsed command line, and its tests |
| headless-render | `game/crates/game/src/headless.rs`, `game/crates/game/src/headless/tests.rs` | A run with no window, its state dump and its picture, pictures of menu screens, and its tests |
| headless-render | `game/crates/game/tests/headless.rs` | Tests that run the program itself, headless |
| headless-render | `game/crates/sim/src/digest.rs`, `game/crates/sim/src/digest/tests.rs` | `Instance::digest`, a hash of the simulation's state, and its tests |
| debug-tools | `game/crates/sim/src/test_scenes.rs`, `game/crates/sim/src/test_scenes/tests.rs` | The named test scenes, and their tests |
| debug-tools | `game/crates/game/src/replay.rs`, `game/crates/game/src/replay/tests.rs` | `Replay`, a run's input in a file, recording it and playing it back, and its tests |
| debug-tools | `game/crates/game/build.rs` | Names the build, for replays |
| debug-tools | `game/crates/game/tests/scripts/` | Scripts that the tests play |
| debug-tools | `game/crates/render/src/overlay.rs`, `game/crates/render/src/overlay/tests.rs` | `draw_overlay`: hitboxes, solid tiles and velocity over play, and its tests |
| debug-tools | `game/crates/game/src/frame_log.rs`, `game/crates/game/src/frame_log/tests.rs` | `FrameLog`, the frame times of a run in the window, and its tests |
