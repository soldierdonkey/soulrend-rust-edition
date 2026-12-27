# data

Embeds `game/assets/` in the binary and parses it into typed registries. Behaviour is in the spec: [data](../spec/data.md).

## Files

- `game/crates/data/src/assets.rs`: the embedded folder, keys, `declare_registries!`, `init`, and the tests
- `game/crates/data/build.rs`: rebuilds the crate when a file under `game/assets/` is added, changed or removed
- `game/crates/data/src/assets/registry.rs`: `Registry<T>`
- `game/crates/data/src/debug.rs`: `global_panic!` and the debug flag
- `game/crates/data/src/levenshtein.rs`: `levenshtein` and `closest`, behind "Did you mean"
- `game/crates/data/src/levenshtein/tests.rs`: its tests
- `game/crates/data/src/check.rs`: `check_assets`, every problem in the asset files
- `game/crates/data/src/check/tests.rs`: its tests, on files in memory
- `game/crates/data/src/consts.rs`: sizes that more than one crate uses and that aren't free to change
- `game/crates/data/src/params.rs`: `Params`, the numbers in the params file
- `game/crates/data/src/params/tests.rs`: its tests
- `game/assets/config/params.ron`: the game's own values
- `game/crates/data/test_values/params.ron`: values for tests, which don't change when the game is tuned
- `game/assets/`: the content; each kind belongs to the feature that uses it

## How it works

A data file is JSON or RON, by its extension: `DataFormat` in `assets.rs` parses both.

`declare_registries!` lists every registry once: its type, its module, and the extensions or folders that feed it. It generates a static, a module with `get` and `find_similar`, and its part of `load` and `init`. To add a kind of asset, add its type and one entry there.

`load` parses a list of files and touches no registry. `init` loads the embedded ones and fills the registries. It returns the files that failed to parse; `game` prints them.

`check_assets` loads the embedded files again and returns every `AssetProblem` in them. It needs no `init`, and its tests give it files in memory. `load` notes the registry, key and path of every file in `KeySource`s, so the check knows which keys exist, those of files that don't parse included. A type with a new field that holds a key needs a line in `check.rs`.

`Params::embedded` reads [the params file](../spec/data.md#the-params-file) by its path, apart from `load` and `init`. `main` reads it by `Params::from_dir` instead with [`--data`](../spec/data.md#trying-other-values). To add a number:

1. Add a field to its group in `params.rs`, and to `Params::check`, which doesn't compile without it.
2. Add it to both `params.ron` files, and say in the game's what it does and its unit.
3. Hand it down to the code that uses it, as the group or the whole `Params`. Don't write it in the code.
4. Add it to the **Config / tunables** table of the feature that owns it.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | 1920, 1080 | The canvas |
| `TILE_SIZE` | `game/crates/data/src/consts.rs` | 32 | Canvas pixels per block |
| `HOTBAR_SLOTS`, `INVENTORY_SLOTS` | `game/crates/data/src/consts.rs` | 9, 18 | The player's slots of each kind |

These aren't free to change ([why](../spec/data.md#tunables)). What can be tuned is in `game/assets/config/params.ron`, and each of its values is in the table of the feature that owns it: [movement](movement.md#config--tunables), [kinematics](kinematics.md#config--tunables), [combat](combat.md#config--tunables), [world](world.md#config--tunables), [rendering](rendering.md#config--tunables), [menus](menus.md#config--tunables) and [items](items.md#config--tunables).

## Tests

- `embedded_assets_parse`: every data file parses.
- `json_and_ron_parse_to_the_same_value`: one value from both formats, with an optional field present and one left out.
- `keys_follow_the_path`: how a path becomes a key.
- `check/tests.rs`: each kind of problem, in files in memory, and that the game's own assets have none.
- `params/tests.rs`: the game's params file is sound; each field that is misspelt or missing is named, by trying every one in the file; each value that can't work is named, and an odd one isn't refused; and a folder's file replaces the game's own.
- `levenshtein/tests.rs`: distances, and the order of the suggestions.

## Changes

- 2026-12-27: a move's file has `cost`, which `--check assets` looks at. The params have the group `bars`, and `player.attributes` has `stamina_pause` ([combat](combat.md#changes)).
- 2026-12-27: the params' `poses` has `turn` ([kinematics](kinematics.md#changes)).
- 2026-12-26: a body's file can have `hang` and `climb`, and the params' `movement` has `hang`, `grab_reach` and `climb` ([movement](movement.md#changes)).
- 2026-12-26: `TILE_SIZE` is 32, where it was 128 ([rendering](rendering.md#changes)), and every length in the params file doubled.
- 2026-12-25: the params file's `fall` has `crawl_speed` ([combat](combat.md#changes)).
- 2026-12-25: the params file's `fall` has `get_up` ([combat](combat.md#changes)).
- 2026-12-25: the params file's `fall` has `settle`, `friction`, `drag` and `topple` ([combat](combat.md#changes)).
- 2026-12-25: `--check assets` looks at a parry's `ticks` and `lines` ([combat](combat.md#changes)).
- 2026-12-25: `--check assets` looks at a strike's `own_push` ([combat](combat.md#changes)).
- 2026-12-25: the params file has the groups `balance` and `fall` ([combat](combat.md#changes)).
- 2026-12-25: `--check assets` looks at a move's `push` and `reach` ([combat](combat.md#changes)).
- 2026-12-25: `--check assets` looks at the `weight` of each part of a body, and at how high a leg's hip is ([kinematics](kinematics.md#changes)).
- 2026-12-25: `--check assets` looks at a weapon's `edge`, and at a strike's `damage` and `startup` ([combat](combat.md#changes)).
- 2026-12-25: `--check assets` looks at a weapon's `moveset` and `weight_index`, and at movesets and moves ([combat](combat.md#changes)). A registry's `get` gives a value for the whole run, not only for as long as the key it was asked by.
- 2026-12-25: `--check assets` reports a slot number that isn't there, such as `Hotbar(9)`, which stopped play when it was drawn. How many slots there are moved from `sim`'s `Inventory` to `consts.rs`, so that the check knows it.
- 2026-12-25: `--check assets` looks at the `picked` three-patch of a `SlotGrid` ([menus](menus.md)).
- 2026-12-25: the params file has the group `poses`, and `movement` has `duck_walk` ([kinematics](kinematics.md#changes)).
- 2026-12-25: poses are data files, in the new registry `pose`, and `--check assets` looks at them ([kinematics](kinematics.md#changes)).
- 2026-12-25: `prompts.x` and `prompts.line_height` are gone from the params file: the instance screens have their text's places in their own files ([menus](menus.md)).
- 2026-12-25: `--check assets` looks at a screen's `keys`: the screens they open, and that neither is Escape or E ([menus](menus.md)).
- 2026-12-25: `--check assets` looks at the skin of a `SlotGrid`, and reports one with no slots or no room for them ([menus](menus.md)).
- 2026-12-24: [the spec](../spec/data.md#from-json-to-ron) says how each Rust type is written in RON, how to convert a file, and how to find those left. Every row of its table was parsed in both formats, and gave the same value.
- 2026-12-24: every number that sets how the game plays or how its text is laid out is in the params file, and rule 9 of [AGENTS.md](../../AGENTS.md) says so (`data-params-file`). No value changed. Until the move was done, a test checked that the file had the values that the code had.
- 2026-12-24: added `--data DIR`, which runs with other params without a rebuild. A copy with `walk_speed` at 10 was run headless: the player walked 5 blocks in half a second, not 3.5.
- 2026-12-24: the last numbers moved to the params file: text, tooltips and prompts. `FONT_SIZE`, `LINE_HEIGHT`, `PROMPT_FONT_SIZE` and `ITEM_SIZE` are gone from `consts.rs`.
- 2026-12-24: the simulation uses the `movement` and `player` params ([movement](movement.md)).
- 2026-12-24: added `Params`, read from `game/assets/config/params.ron`, and the check covers that file. Nothing uses the values yet.
- 2026-12-23: cargo notices a new asset file, so nothing has to be touched to rebuild.
- 2026-12-23: `cargo test` fails on any problem in the assets, and the check is in rule 7 of [AGENTS.md](../../AGENTS.md).
- 2026-12-23: every data file parses: `test:iron_axe` and `soulrend:basic` are fixed.
- 2026-12-23: `check_assets` lists what is wrong with the asset files: those that don't parse, that nothing reads or that share a key, and references to keys that don't exist.
- 2026-12-23: `levenshtein` gives equal strings a distance of zero, and counts a changed letter once. `closest` picks the suggestions for every registry and for a palette's colours, in the same order every time.
- 2026-12-22: the loader reads RON beside JSON, with the new dependency `ron`. `AssetError` gives the file's path as well as its key.
- 2026-12-22: `FONT_SIZE` 64 to 32, and `LINE_HEIGHT` and `PROMPT_FONT_SIZE` added, for the new font ([rendering](rendering.md)).
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Sprites and the font moved to [rendering](rendering.md), so `init` needs no window and returns its errors.

## Gotchas

- `include_dir` alone doesn't make cargo notice a new asset file. `build.rs` does: without it, `--check assets` passes over a file that was just added.
