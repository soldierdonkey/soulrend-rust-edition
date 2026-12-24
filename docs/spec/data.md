# data

## Summary

Every file under `game/assets/` is embedded in the binary and parsed at start into typed, read-only registries. Code finds content by key.

## Decisions

- The Content row in [decisions](../decisions.md#decisions).
- The Content format row in [decisions](../decisions.md#decisions).

## Model

- **`Registry<T>`** (`data`): a map from key to `T`, set once.
- **`AssetError`** (`data`): the key, path and message of a data file that didn't parse. Files of different types can share a key, so the path says which one.
- **`AssetProblem`** (`data`): one thing wrong with one file: its key, path, the problem, and the closest keys to a missing one.
- One type per asset kind, all in `data`: `TileRegistryData`, `ItemRegistryData`, `UiScreenRegistryData`, `ThreePatchRegistryData`, `Palette`, `HexColor`, `ModularSprite`, `ModularSpriteLayer`, `SoundRegistryData`, `MovesetRegistryData`, and the kinematics types ([kinematics](kinematics.md#model)).

## Behaviour

### Keys

A file at `game/assets/<namespace>/<type>/<path>/<name>.<ext>` gets the key `<namespace>:<path>/<name>`. The type folder isn't in the key. A file named `main` or `data` takes its folder's key, so `game/assets/test/tiles/grass/` holds both the tile `test:grass` (`data.json`) and the sprite `test:grass` (`main.png`).

Files fewer than two folders deep are ignored, except the font, which is read from `game/assets/config/font.ttf`.

### From JSON to RON

The loader accepts `ron` files beside `json` ones, by the same type folders and keys. Every new data file is RON, and a JSON file is converted when it is next edited. JSON support goes when no JSON file is left.

In RON, an optional field is written as its plain value, without `Some(...)` (the `implicit_some` extension, on for every file), or left out.

### Which registry

The extension decides first: `png` is a sprite (made in `render`), `wav` and `ogg` a sound, `lang` a language file. A data file (`json` or `ron`) goes by its type folder, and each registry accepts several spellings, listed in `declare_registries!` in `game/crates/data/src/assets.rs`. A data file in a folder that no registry lists is skipped without a message.

### After parsing

1. In a palette's `colors`, `self` becomes the palette's own key, and its `integrated_colors` are registered as `<palette>/<name>`.
2. An item's `integrated_sprite` is registered as a modular sprite under the item's key.
3. `render` then bakes each modular sprite into a texture ([rendering](rendering.md#sprites)).

### Missing keys

`get` returns an `Option`. Code that can't go on without the asset calls `global_panic!`, which names the key and suggests the three closest ones.

## Interfaces

- **`assets::init() -> Vec<AssetError>`**: fills every registry. Needs no window.
- **`check::check_assets() -> Vec<AssetProblem>`**: every problem in the embedded files. Needs neither `init` nor a window.
- **`assets::<registry>::get`, `iter`, `find_similar`** for the data file registries.
- **`assets::files_with_extension`, `assets::file`**: raw embedded bytes, for `render`.
- **`debug::debug_frame`, `debug::set_debug_frame`**: whether this frame prints its debug output.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | The canvas | canvas pixels |
| `TILE_SIZE` | same | One block on the canvas | canvas pixels |
| `ITEM_SIZE` | same | An inventory slot | canvas pixels |
| `FONT_SIZE` | same | Rich text | canvas pixels |
| `LINE_HEIGHT` | same | From one line of rich text to the next | canvas pixels |
| `PROMPT_FONT_SIZE` | same | The prompts on the instance screens and in play | canvas pixels |

## Edge cases

- **A file that doesn't parse** is reported and left out; the game goes on until something needs it.
- **`init` called twice:** the first call wins, with a warning per registry.
- **Two files with one key and kind:** the one read later wins, with no message.
- **References between assets** (an item's `sprite`, a tile's texture) aren't checked at start ([data-asset-check](../todo/data-asset-check.md)).

## Deferred

None.

## Rationale

Embedding keeps the game one file with nothing to install. Keys leave the type folder out, so an item, its sprite and its modular sprite can share one name.
