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
| readme | `README.md` | What the project is, its status, how to run it and the workflow |
| changelog | `CHANGELOG.md` | Changes a player would notice, newest first |
| — | `LICENSE`, `.gitignore`, `.aiexclude` | The licence, and the paths git and AI tools ignore |
| — | `docs/README.md` | Docs index, terms and feature index |
| — | `docs/vision.md`, `docs/decisions.md`, `docs/roadmap.md` | What the game is; decisions and open questions; the order of the work |
| — | `docs/feature-map.md` | This file |
| — | `docs/_template.md`, `docs/features/` | The feature doc template, and one doc per feature |
| — | `docs/spec/` | The systems spec: its index, its template and one file per system |
| — | `docs/TODO.md`, `docs/todo/` | The todo index; the workflow, the template and one file per open todo |

## Code and assets

| Feature | Path | What it does |
| --- | --- | --- |
| architecture | `Cargo.toml` | The virtual workspace, the shared dependency versions, the shared lints |
| architecture | `Cargo.lock` | The resolved versions |
| architecture | `rust-toolchain.toml` | The pinned toolchain, with clippy and rustfmt |
| architecture | `scripts/check-crate-graph.sh` | Checks the crate graph's rules with `cargo tree` |
| architecture | `crates/data/Cargo.toml`, `crates/sim/Cargo.toml`, `crates/render/Cargo.toml`, `crates/game/Cargo.toml` | Each crate's manifest |
| architecture | `crates/data/src/lib.rs`, `crates/sim/src/lib.rs`, `crates/render/src/lib.rs` | Each library's module list |
| data | `crates/data/src/assets.rs` | The embedded folder, keys, `declare_registries!`, `init`, and the tests |
| data | `crates/data/src/assets/registry.rs` | `Registry<T>` |
| data | `crates/data/src/debug.rs` | `global_panic!` and the debug flag |
| data | `crates/data/src/levenshtein.rs` | The distance behind "Did you mean" |
| data | `crates/data/src/consts.rs` | Sizes that more than one crate uses |
| data | `assets/` | The content; each kind belongs to the feature that uses it |
| main-loop | `crates/game/src/main.rs` | Start-up, the frame, the canvas scaled to the window |
| main-loop | `crates/game/src/config.rs` | The window's settings |
| main-loop | `crates/game/src/runtime.rs` | `Runtime`, `Inputs` and the mouse position |
| main-loop | `crates/game/src/state.rs` | `GameState` and `InGameState` |
| main-loop | `crates/game/src/in_game.rs` | One frame of play: input, movement, drawing |
| main-loop | `crates/game/src/controls.rs` | The keyboard into `Actions` |
| movement | `crates/sim/src/movement.rs` | `Movement`: a step and its collisions |
| movement | `crates/sim/src/movement/tests.rs` | Its tests |
| movement | `crates/sim/src/rect.rs` | `Rect` |
| movement | `crates/sim/src/creature.rs` | `Creature`: movement, kinematics and place |
| movement | `crates/sim/src/player.rs`, `crates/sim/src/player/actions.rs`, `crates/sim/src/player/attributes.rs`, `crates/sim/src/player/stats.rs` | `Player`, its `Actions`, `Attributes` and `Stats` |
| movement | `crates/sim/src/helper.rs`, `crates/sim/src/helper/approach.rs`, `crates/sim/src/helper/direction.rs` | `Vec2` for serde, `approach`, `Direction` |
| world | `crates/sim/src/environment.rs`, `crates/sim/src/world.rs` | `Environment` and `World` |
| world | `crates/sim/src/scene.rs` | `Scene` and `SceneMap`, with collision for any box |
| world | `crates/sim/src/tile.rs` | `Tile` and `TileData` |
| world | `crates/sim/src/terrain.rs`, `crates/sim/src/terrain/hills.rs` | `generate_hills` |
| world | `crates/data/src/tiles.rs` | `TileType` and `TileRegistryData` |
| world | `assets/test/tiles/`, `assets/utility/tiles/` | The tiles |
| kinematics | `crates/data/src/kinematics.rs` | The registry types |
| kinematics | `crates/sim/src/kinematics.rs` | The per-creature state |
| kinematics | `crates/sim/src/kinematics.rs.disabled` | The version before the rework, commented out and not compiled |
| kinematics | `assets/soulrend/kinematics/`, `assets/soulrend/pose/`, `assets/test/demo/`, `assets/test/limbs/` | Bodies, poses and limb textures |
| items | `crates/data/src/items.rs` | `ItemRegistryData` and `ItemType` |
| items | `crates/data/src/items/affixes.rs`, `crates/data/src/items/armor.rs`, `crates/data/src/items/rarity.rs`, `crates/data/src/items/weapons.rs` | Affixes, armour, rarity, and weapons with their moves |
| items | `crates/sim/src/item.rs` | `Item`, one held item |
| items | `crates/sim/src/player/inventory.rs` | `Inventory` and slot swaps |
| items | `crates/game/src/tooltip.rs` | The tooltip's text and drawing |
| items | `assets/test/items/` | The test items |
| menus | `crates/data/src/ui.rs` | The types a screen's JSON parses into, `UiAction` and `SlotBinding` |
| menus | `crates/game/src/menu.rs` | The module list |
| menus | `crates/game/src/menu/screen.rs` | `render_screen` and carrying out actions |
| menus | `crates/game/src/menu/widget.rs` | Drawing widgets and reading the mouse |
| menus | `crates/game/src/menu/layout.rs` | Where windows and widgets go |
| menus | `crates/game/src/menu/main_menu.rs`, `crates/game/src/menu/instance_manager.rs`, `crates/game/src/menu/instance_creator.rs` | The three menu states |
| menus | `assets/soulrend/gui/`, `assets/menu/` | Screens and button textures |
| rendering | `crates/render/src/sprites.rs` | Textures from the PNGs, baked modular sprites, the font |
| rendering | `crates/render/src/scene.rs` | `draw_scene`: the tiles in view |
| rendering | `crates/render/src/player.rs` | `draw_player`, which draws nothing yet |
| rendering | `crates/render/src/threepatch.rs` | `draw_3_patch_window` |
| rendering | `crates/render/src/rich_text.rs` | `draw_rich_text` |
| rendering | `crates/render/src/hex_to_color.rs` | A hex number into a `Color` |
| rendering | `crates/data/src/palette.rs` | `Palette`, `HexColor` and `ModularSprite` |
| rendering | `assets/soulrend/palettes/`, `assets/soulrend/window/`, `assets/config/`, `assets/entity/` | Palettes, window skins, the font, an unused player sprite |

## Planned tools

| Feature | Path | What it does |
| --- | --- | --- |
| headless-render | `crates/game/src/args.rs` (planned) | The command line |
| headless-render | `crates/game/src/headless.rs` (planned) | A run with no player: the state dump and the PNG |
| debug-tools | `crates/sim/src/test_scenes.rs` (planned) | The named test scenes |
| debug-tools | `crates/game/src/replay.rs` (planned) | Recording and playing back input |
| debug-tools | `crates/render/src/overlay.rs` (planned) | Hitboxes and collision state |
| debug-tools | `crates/game/src/frame_log.rs` (planned) | The frame-time log |
