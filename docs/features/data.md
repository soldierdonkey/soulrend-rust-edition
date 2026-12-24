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
- `game/crates/data/src/consts.rs`: sizes that more than one crate uses
- `game/assets/`: the content; each kind belongs to the feature that uses it

## How it works

A data file is JSON or RON, by its extension: `DataFormat` in `assets.rs` parses both.

`declare_registries!` lists every registry once: its type, its module, and the extensions or folders that feed it. It generates a static, a module with `get` and `find_similar`, and its part of `load` and `init`. To add a kind of asset, add its type and one entry there.

`load` parses a list of files and touches no registry. `init` loads the embedded ones and fills the registries. It returns the files that failed to parse; `game` prints them.

`check_assets` loads the embedded files again and returns every `AssetProblem` in them. It needs no `init`, and its tests give it files in memory. `load` notes the registry, key and path of every file in `KeySource`s, so the check knows which keys exist, those of files that don't parse included. A type with a new field that holds a key needs a line in `check.rs`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | 1920, 1080 | The canvas |
| `TILE_SIZE` | `game/crates/data/src/consts.rs` | 128 | Canvas pixels per block |
| `ITEM_SIZE` | `game/crates/data/src/consts.rs` | 120 | An inventory slot |
| `FONT_SIZE` | `game/crates/data/src/consts.rs` | 32 | Rich text |
| `LINE_HEIGHT` | `game/crates/data/src/consts.rs` | 40 | From one line of rich text to the next |
| `PROMPT_FONT_SIZE` | `game/crates/data/src/consts.rs` | 64 | The prompts on the instance screens and in play |

## Tests

- `embedded_assets_parse`: every data file parses.
- `json_and_ron_parse_to_the_same_value`: one value from both formats, with an optional field present and one left out.
- `keys_follow_the_path`: how a path becomes a key.
- `check/tests.rs`: each kind of problem, in files in memory, and that the game's own assets have none.
- `levenshtein/tests.rs`: distances, and the order of the suggestions.

## Changes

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
