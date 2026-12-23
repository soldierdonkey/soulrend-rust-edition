# data

Embeds `game/assets/` in the binary and parses it into typed registries. Behaviour is in the spec: [data](../spec/data.md).

## Files

- `game/crates/data/src/assets.rs`: the embedded folder, keys, `declare_registries!`, `init`, and the tests
- `game/crates/data/src/assets/registry.rs`: `Registry<T>`
- `game/crates/data/src/debug.rs`: `global_panic!` and the debug flag
- `game/crates/data/src/levenshtein.rs`: the distance behind "Did you mean"
- `game/crates/data/src/consts.rs`: sizes that more than one crate uses
- `game/assets/`: the content; each kind belongs to the feature that uses it

## How it works

A data file is JSON or RON, by its extension: `DataFormat` in `assets.rs` parses both.

`declare_registries!` lists every registry once: its type, its module, and the extensions or folders that feed it. It generates a static, a module with `get` and `find_similar`, and its part of `init`. To add a kind of asset, add its type and one entry there.

`init` returns the files that failed to parse; `game` prints them.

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

- `embedded_assets_parse`: every data file parses except the three in `KNOWN_BROKEN`. Fixing one means taking it off the list.
- `json_and_ron_parse_to_the_same_value`: one value from both formats, with an optional field present and one left out.
- `keys_follow_the_path`: how a path becomes a key.

## Changes

- 2026-12-22: the loader reads RON beside JSON, with the new dependency `ron`. `AssetError` gives the file's path as well as its key.
- 2026-12-22: `FONT_SIZE` 64 to 32, and `LINE_HEIGHT` and `PROMPT_FONT_SIZE` added, for the new font ([rendering](rendering.md)).
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Sprites and the font moved to [rendering](rendering.md), so `init` needs no window and returns its errors.

## Gotchas

- **Three files don't parse:** `soulrend:test` ([kinematics-rework](../todo/kinematics-rework.md)), `test:iron_axe` and `soulrend:basic` ([data-asset-check](../todo/data-asset-check.md)).
- **`levenshtein` is wrong:** two equal strings can get a distance above zero, because the insertion and substitution costs are swapped. Only the suggestions suffer ([data-asset-check](../todo/data-asset-check.md)).
- **A new asset file may not be noticed** by cargo, which tracks only the files already embedded. Touch `game/crates/data/src/assets.rs` to rebuild.
