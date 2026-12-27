# data

## Summary

Every file under `game/assets/` is embedded in the binary and parsed at start into typed, read-only registries. Code finds content by key. The numbers that set how the game plays are in one file beside them, [the params file](#the-params-file).

## Decisions

- The Content row in [decisions](../decisions.md#decisions).
- The Content format row in [decisions](../decisions.md#decisions).

## Model

- **`Registry<T>`** (`data`): a map from key to `T`, set once.
- **`AssetError`** (`data`): the key, path and message of a data file that didn't parse. Files of different types can share a key, so the path says which one.
- **`AssetProblem`** (`data`): one thing wrong with one file: its key, path, the problem, and the closest keys to a missing one.
- **`Params`** (`data`): the numbers in [the params file](#the-params-file), in groups: `movement`, `poses`, `balance`, `fall`, `player`, `terrain`, `text`, `tooltip`, `prompts` and `bars`.
- One type per asset kind, all in `data`: `TileRegistryData`, `ItemRegistryData`, `UiScreenRegistryData`, `ThreePatchRegistryData`, `Palette`, `HexColor`, `ModularSprite`, `ModularSpriteLayer`, `SoundRegistryData`, `MoveRegistryData` and `MovesetRegistryData` ([combat](combat.md#moves)), and the kinematics types, `PoseRegistryData` among them ([kinematics](kinematics.md#model)).

## Behaviour

### Keys

A file at `game/assets/<namespace>/<type>/<path>/<name>.<ext>` gets the key `<namespace>:<path>/<name>`. The type folder isn't in the key, but every folder under it is: `game/assets/soulrend/gui/gui/main_menu/play/normal.png` is `soulrend:gui/main_menu/play/normal`. A file named `main` or `data` takes its folder's key, so `game/assets/test/tiles/grass/` holds both the tile `test:grass` (`data.json`) and the sprite `test:grass` (`main.png`).

Files fewer than two folders deep are ignored, except two that are read by their paths and have no key: the font, `game/assets/config/font.ttf` (`FONT_PATH`), and [the params file](#the-params-file), `game/assets/config/params.ron` (`PARAMS_PATH`).

### From JSON to RON

The loader accepts `ron` files beside `json` ones, by the same type folders and keys. Every new data file is RON, and a JSON file is converted when it is next edited. JSON support goes when no JSON file is left.

| Rust type | JSON | RON |
| --- | --- | --- |
| Struct | `{"border_size": 20, "padding": 20}` | `(border_size: 20, padding: 20)` |
| Map, such as a palette's `colors` | `{"main": "self/main"}` | `{"main": "self/main"}` |
| `Vec` | `["a", "b"]` | `["a", "b"]` |
| Tuple, or an array of fixed size such as `[u8; 4]` | `[960, 240]` | `(960, 240)` |
| Enum variant | `"Center"` | `Center` |
| Variant with values | `{"Coordinates": [0, 300]}` | `Coordinates(0, 300)` |
| Variant with named fields | `{"SpriteButton": {"action": "CloseCurrentMenu", "sprite": "a:b"}}` | `SpriteButton(action: CloseCurrentMenu, sprite: "a:b")` |
| Variant that holds a struct, such as `Ui(UiSliceConfig)` | `{"Ui": {"sprite": "a:b", ...}}` | `Ui((sprite: "a:b", ...))`, with two pairs of brackets |

- An `f32` can be written as a whole number.
- An optional field is written as its plain value, without `Some(...)` (the `implicit_some` extension, on for every file), or left out.

To convert a file:

1. Before the change, save what shows it, with the command for that kind of change in rule 7 of [AGENTS.md](../../AGENTS.md).
2. Write the `.ron` file in the same folder with the same name, so the key stays the same, and delete the `.json` in the same commit.
3. Run the command again, and compare as rule 7 says.
4. Grep the docs and the code for the old file name, comments included.

`find game/assets -name '*.json'`, from the repo root, lists the files that are left.

### Which registry

The extension decides first: `png` is a sprite (made in `render`), `wav` and `ogg` a sound, `lang` a language file. A data file (`json` or `ron`) goes by its type folder, and each registry accepts several spellings, listed in `declare_registries!` in `game/crates/data/src/assets.rs`. A data file in a folder that no registry lists is skipped, and only [the check](#the-check) says so.

### After parsing

1. In a palette's `colors`, `self` becomes the palette's own key, and its `integrated_colors` are registered as `<palette>/<name>`.
2. An item's `integrated_sprite` is registered as a modular sprite under the item's key.
3. `render` then bakes each modular sprite into a texture ([rendering](rendering.md#sprites)).

### The params file

`game/assets/config/params.ron` holds the numbers that set how the game plays and how its text is laid out. What each one does, and its unit, is in a comment beside it.

There is no global. Whatever needs a number is given `Params`, or the group it needs, so a test can use its own. Tests use `Params::for_tests`, which reads `game/crates/data/test_values/params.ron`: values that stay the same when the game is tuned.

Every field is needed. These are errors that name the field:

- One that is missing, misspelt or given twice.
- A number that isn't finite.
- A value that can't work: `movement.jump_speed` of 0 or more, since up is negative; `movement.skin` below 0, or 0.5 or more; `balance.leave` of 0 or less, or more than 1; `fall.drag` outside 0 to 1; `terrain.octaves` outside 1 to 32; and 0 or less for a part of `terrain.size`, `text.size`, `text.line_height`, `tooltip.max_width` or `prompts.size`.

Any other value is taken, however odd.

`main` reads the file once, after `init`. Without a sound one nothing can run, so an error is a message on stderr that names the file, the place in it and the reason, and exit code 1. No window opens.

#### Trying other values

`--data DIR` uses `DIR/params.ron` in place of the game's own file, in the window or with `--headless`, with no rebuild. Start from a copy of the game's file. From `game/`:

```
$ mkdir -p target/tuning && cp assets/config/params.ron target/tuning/
$ cargo run -q -- --headless --test-scene flat --hold right --data target/tuning
```

- **It replaces the whole file.** The game's own values are never filled in for a field, a file or a folder that is missing: that is an error, since the run would look like an answer about other values.
- **stderr has a line** that says which folder is used.
- **To compare two sets of values,** play one [script](debug-tools.md#playing-one) with each.
- **It can't go with `--record`,** since a replay doesn't say which values it was played with, or with `--check` and `--list-screens`, which don't use them. To record with new values, put them in the game's file and rebuild.

### Missing keys

`get` returns an `Option`. Code that can't go on without the asset calls `global_panic!`, which names the key and suggests the three closest ones.

### The check

`check_assets` lists what is wrong with the files, one `AssetProblem` each:

- A file that doesn't parse. What refers to it isn't a second problem.
- A key that no file gives, in any field that names another asset:
  - a tile's sprite, an item's `sprite` and `palette`, and a weapon's `sprite` and `moveset`
  - a palette's `colors`, and its `background`, which needs a three-patch and its textures. The names in its `thresholds` have to be in its `colors`
  - a modular sprite's bases, which have to be PNGs, and palettes
  - a screen's windows, each look of its widgets that is drawn and the mark of a picked slot ([menus](menus.md#widgets)), and the screen that `OpenMenu` names, on a widget or a key
  - every part and sprite of a body, and its poses ([kinematics](kinematics.md#the-files))
  - a moveset's moves and its `stance`, and a move's key poses
- [The params file](#the-params-file), if it is missing or has an error.
- A file that nothing reads: a data file whose type folder no registry lists, and any file fewer than two folders deep but the font and the params file. A file whose name starts with a dot is let off.
- Two files that give one key in one registry, or two PNGs that give one sprite.
- A weapon whose `length` or `weight_index` isn't more than 0, or whose `grip` and `tip` are one point ([items](items.md#a-weapons-sprite)). One whose `edge` isn't two fractions from 0 to 1, the smaller first.
- A part of a body whose `weight` isn't more than 0, and a leg whose hip isn't above the bottom of the hitbox: how soon a [push](combat.md#push) dies away comes from both.
- A pose with a number that isn't finite.
- A parry in a moveset's `strikes`, or a strike in its `parries`.
- A [move](combat.md#moves) with an `active` of 0, a `cost` or a `push` below 0 or not finite, a `walk` or a `reach` that isn't from 0 to 1, or no key poses.
- A strike with a `startup` of 0, a `damage` below 0 or not finite, or an `own_push` that isn't finite.
- A parry whose `ticks` aren't two ticks of its `active`, the earlier first, or with no `lines`.
- A move's key pose at tick 0, not after the one before it, past the move's end, or with the weapon half a turn or more from the one before it. A pose that leaves the weapon out has it straight ahead.
- A palette with no `thresholds`, or a modular sprite with no `layers`.
- A `SlotGrid` with no slots, or whose size leaves no room for them, and Escape or E in a screen's `keys` ([menus](menus.md#keys)).
- A slot number that the player doesn't have, on a widget or in `SwitchItemWithMouse`, such as `Hotbar(9)`.

It doesn't decode PNGs or the font: one that is broken still stops the game at start. Keys written in the code aren't checked either.

## Interfaces

- **`assets::init() -> Vec<AssetError>`**: fills every registry. Needs no window.
- **`params::Params::embedded() -> Result<Params, String>`**: the game's own values. Needs neither `init` nor a window. **`Params::from_dir(folder)`**: the values in another folder's file. **`Params::for_tests()`**: the tests' values.
- **`check::check_assets() -> Vec<AssetProblem>`**: every problem in the embedded files. Needs neither `init` nor a window.
- **`assets::<registry>::get`, `iter`, `find_similar`** for the data file registries.
- **`assets::files_with_extension`, `assets::file`**: raw embedded bytes, for `render`.
- **`debug::debug_frame`, `debug::set_debug_frame`**: whether this frame prints its debug output.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `movement`, `poses`, `balance`, `fall`, `player`, `terrain`, `text`, `tooltip`, `prompts`, `bars` | [the params file](#the-params-file) | How the game plays and how its text is laid out. Each is in its own system's table | in the file |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | The canvas | canvas pixels |
| `TILE_SIZE` | same | One block on the canvas | canvas pixels |
| `HOTBAR_SLOTS`, `INVENTORY_SLOTS` | same | How many [slots](items.md#the-inventory) a player has of each kind | slots |

Those in `consts.rs` are constants, since other files are made to fit them. The screens' files name each slot by its number. The coordinates in every screen's file are for a canvas of `LOGICAL_WIDTH` by `LOGICAL_HEIGHT`. Textures have 32 pixels to a block, bodies are sized to be whole canvas pixels at 32 a block, and with the canvas `TILE_SIZE` sets how much of the map is in view, which the test scenes are made for.

## Edge cases

- **A file that doesn't parse** is reported and left out; the game goes on until something needs it.
- **`init` called twice:** the first call wins, with a warning per registry.
- **Two files with one key and kind:** the one read later wins, and only [the check](#the-check) says so.
- **A reference to a missing asset** isn't noticed at start, only by [the check](#the-check). In the game it is usually a panic when something first draws it.

## Deferred

None.

## Rationale

Embedding keeps the game one file with nothing to install. Keys leave the type folder out, so an item, its sprite and its modular sprite can share one name.
