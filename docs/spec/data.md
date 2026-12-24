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

Files fewer than two folders deep are ignored, except the font, which is read from `game/assets/config/font.ttf` (`FONT_PATH`).

### From JSON to RON

The loader accepts `ron` files beside `json` ones, by the same type folders and keys. Every new data file is RON, and a JSON file is converted when it is next edited. JSON support goes when no JSON file is left.

In RON, an optional field is written as its plain value, without `Some(...)` (the `implicit_some` extension, on for every file), or left out.

### Which registry

The extension decides first: `png` is a sprite (made in `render`), `wav` and `ogg` a sound, `lang` a language file. A data file (`json` or `ron`) goes by its type folder, and each registry accepts several spellings, listed in `declare_registries!` in `game/crates/data/src/assets.rs`. A data file in a folder that no registry lists is skipped, and only [the check](#the-check) says so.

### After parsing

1. In a palette's `colors`, `self` becomes the palette's own key, and its `integrated_colors` are registered as `<palette>/<name>`.
2. An item's `integrated_sprite` is registered as a modular sprite under the item's key.
3. `render` then bakes each modular sprite into a texture ([rendering](rendering.md#sprites)).

### Missing keys

`get` returns an `Option`. Code that can't go on without the asset calls `global_panic!`, which names the key and suggests the three closest ones.

### The check

`check_assets` lists what is wrong with the files, one `AssetProblem` each:

- A file that doesn't parse. What refers to it isn't a second problem.
- A key that no file gives, in any field that names another asset:
  - a tile's sprite, an item's `sprite` and `palette`, and a weapon's `sprite`
  - a palette's `colors`, and its `background`, which needs a three-patch and its textures. The names in its `thresholds` have to be in its `colors`
  - a modular sprite's bases, which have to be PNGs, and palettes
  - a screen's windows, each look of its widgets that is drawn ([menus](menus.md#widgets)), and the screen that `OpenMenu` names
  - every part and sprite of a body ([kinematics](kinematics.md#the-files))
- A file that nothing reads: a data file whose type folder no registry lists, and any file fewer than two folders deep but the font. A file whose name starts with a dot is let off.
- Two files that give one key in one registry, or two PNGs that give one sprite.
- A palette with no `thresholds`, or a modular sprite with no `layers`.

It doesn't decode PNGs or the font: one that is broken still stops the game at start. Keys written in the code aren't checked either.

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
- **Two files with one key and kind:** the one read later wins, and only [the check](#the-check) says so.
- **A reference to a missing asset** isn't noticed at start, only by [the check](#the-check). In the game it is usually a panic when something first draws it.

## Deferred

- A weapon's `moveset` isn't checked: nothing reads movesets yet, and there are none. The check should cover it once combat does.

## Rationale

Embedding keeps the game one file with nothing to install. Keys leave the type folder out, so an item, its sprite and its modular sprite can share one name.
