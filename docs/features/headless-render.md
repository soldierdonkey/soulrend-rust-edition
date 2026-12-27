# headless-render

Runs parts of the game from the command line with no player. Behaviour and what is built are in the spec: [headless-render](../spec/headless-render.md#status).

## Files

- `game/crates/game/src/args.rs`: `Args`, the parsed command line, and `USAGE`
- `game/crates/game/src/args/tests.rs`: its tests
- `game/crates/game/src/headless.rs`: `run`, a run with no window, the state dump, the picture, and menu screens
- `game/crates/game/src/headless/tests.rs`: its tests
- `game/crates/game/tests/headless.rs`: tests that run the program itself
- `game/crates/sim/src/digest.rs`: `Instance::digest`, a hash of the simulation's state
- `game/crates/sim/src/digest/tests.rs`: its tests
- `game/crates/game/src/frame.rs`: `new_painter`, `new_canvas` and `draw_frame`, which draw the pictures (it belongs to [main-loop](main-loop.md))
- `game/crates/render/src/pixels.rs`: `Pixels::to_png` (it belongs to [rendering](rendering.md))
- `game/crates/game/src/state.rs`: `InGameState::camera` (it belongs to [main-loop](main-loop.md))
- `game/crates/game/src/main.rs`: what each command line starts, and the exit codes (it belongs to [main-loop](main-loop.md))

## How it works

`main` gives `Args::parse` the command line before anything else, so nothing is loaded and no window is open. `Args::parse` prints nothing and never exits. On an `ArgsError`, `main` prints the error and `USAGE` to stderr and exits with code 2.

With `--check assets`, `main` prints what `data::check::check_assets` finds ([data](data.md)) and never calls `app::run`.

With `--headless`, `main` parses the assets, reads the params ([data](data.md)) and calls `headless::run`, which never touches winit, and touches wgpu only with `--out`. It makes an `Instance` ([world](world.md)), in a test scene if `--test-scene` names one ([debug-tools](debug-tools.md)), and `simulate` steps it and writes a `StateDump` ([its fields](../spec/headless-render.md#the-state-dump)), with a `CreatureDump` for each of `Instance::creatures`. `simulate` writes to any `Write`, so a test can read what it wrote.

With `--out`, `run` opens a `Drawing` first: the graphics device, and the `Painter` with its sprites. After `simulate`, it puts the instance in a new `InGameState`, and `Drawing::picture` draws one frame of it with `draw_frame` and a frame time of 0. No tick runs, and the state before the last tick is the same as the current one, so the instance is drawn exactly as it is. `--camera` goes in `InGameState::camera`, and `--overlay` in `Runtime::overlay`. `save` writes the PNG. `Drawing::picture` takes any `Runtime` and `Inputs`, so it can draw a menu too.

With `--screen`, `save_screen` takes the place of all that. It makes a `Runtime` that is in play only if the screen `needs_instance`, gives a real `InputState` the mouse's place and button, opens the screen with the menus' own `open_screen`, and draws with `draw_frame` ([main-loop](main-loop.md)). All the drawing is in `quietly`, since a wrong key in a screen's file is a panic with a useful message. `main` calls `Args::check_keys` after the assets are parsed, so an unknown screen is a bad command line like any other.

An asset that the instance needs and that is missing or broken is a panic in `sim` (`global_panic!`). `quietly` turns it into a message, and `main` exits with code 1. A sprite or a font that doesn't decode goes the same way.

```
$ cargo run -q -- --headless --ticks 120 2>/dev/null
(scene:"first_scene",tick:120,digest:"d7da51cc112ef1d3",creatures:[(name:"Player",position:(x:2.0,y:47.0),velocity:(x:0.0,y:0.0),is_grounded:true,hp:100.0,facing:Right,weapon:Some("test:iron_axe"))])
```

Walking right, with a line every 10 ticks:

```
$ cargo run -q -- --headless --ticks 20 --every 10 --hold right 2>/dev/null
(scene:"first_scene",tick:0,digest:"fdc42309eb6988dc",creatures:[(name:"Player",position:(x:2.0,y:47.0),velocity:(x:0.0,y:0.0),is_grounded:false,hp:100.0,facing:Right,weapon:Some("test:iron_axe"))])
(scene:"first_scene",tick:10,digest:"525148b908ccdb08",creatures:[(name:"Player",position:(x:3.1250005,y:47.0),velocity:(x:9.0,y:0.0),is_grounded:true,hp:100.0,facing:Right,weapon:Some("test:iron_axe"))])
(scene:"first_scene",tick:20,digest:"e8cfbf00e7eb253a",creatures:[(name:"Player",position:(x:4.6250014,y:47.0),velocity:(x:9.0,y:0.0),is_grounded:true,hp:100.0,facing:Right,weapon:Some("test:iron_axe"))])
```

A picture of the player against a wall, to look at:

```
$ cargo run -q -- --headless --test-scene wall --hold right --out target/headless/wall.png
```

The inventory with the tooltip of the axe in the first hotbar slot:

```
$ cargo run -q -- --headless --screen soulrend:inventory --mouse 400,870 --out target/headless/inventory.png
```

`--item hotbar:2=test:iron_axe` puts an item in a slot first. The names of the slots come from `Inventory::slots`, so a new slot needs a name in `slot_name` before it compiles.

`--click` draws twice. The first frame has the click in its `Inputs`, and `update_screen` carries out the action after it has drawn, so that frame still shows the screen as it was. The second is the one that is saved. `game_for` puts the screen on top of the stack, and `draw_frame` draws both frames, so the second shows whatever is on top by then.

To find where a widget is, add up the centres in the screen's file: the canvas's middle is 960,540, a window with `Center` is there, and each group and widget is measured from the centre of what it is in.

With `--script`, the instance and each tick come from a `Playback` ([debug-tools](debug-tools.md#replays)). `simulate` takes the function that runs one tick, so it doesn't know where the `Actions` come from.

To add an option, add a field to `Args`, an arm to the `match` in `Args::parse`, and a line to `USAGE`. If it needs `--headless` or another option, add the pair to `needs` in `Args::check_together`; if it can't go with one, to `not_together`. `point` reads an X,Y.

`Instance::digest` hashes the state, so two runs can be compared by one number ([the digest](../spec/headless-render.md#the-digest)). It names every field of an `Instance`, its scenes and their tiles, so a new field doesn't compile until it is written or left out. The player and each dummy go in as their `Debug` text, so a new field there or in their `Creature` is covered by itself.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `DEFAULT_TICKS` | `game/crates/game/src/headless.rs` | 60 | How many ticks a headless run has without `--ticks` |

## Tests

- `args/tests.rs`: the default, each option, and the message for each kind of bad command line.
- `headless/tests.rs`: which ticks a run writes, the `hp`, the hits, the parries, the push and the balance in a dump, that a closed output is an error, not a panic, that `catch` turns a panic into its message, and that having no graphics driver is a message.
- `game/crates/game/tests/headless.rs`, on the program itself: the exit codes 0 and 2, what goes to stdout and to stderr, that a dump can be parsed, that two runs print the same, that the player stands on the ground, that held directions move it, and that `--test-scene` starts in that scene. For `--out` and `--camera`: the picture's size, its colours and where the wall is; that it shows the last tick itself; that the camera moves the view and stays on the map; that the dump is the same as without it; and that a file that can't be written is named, with exit code 1. A swing by a script: the move is in the dump for each of its ticks and no other, with its phase, and what it hits is pushed away from the player. A miss by a script: no hit is in any dump, and the player's push is. A parry by a script: `met` and `is_parried` are in the dump of the tick of the blow. A fall by a script: the dump goes from `Stumbling` to `Falling`, `GettingUp` and steady. For `--script` and `--overlay`, see [debug-tools](debug-tools.md#tests). For screens: that `--list-screens` prints the keys, that the inventory is over play and shows a tooltip under the mouse, that an item is drawn in the slot it is given, that the main menu is drawn by itself and its button looks hovered or pressed, that a press swaps nothing, that a click swaps a slot both ways, reaches the first and the last of the 18 inventory slots, does nothing beside the widgets, opens the instance manager, closes the inventory and prints what it did, and that an unknown key exits with code 2. For `--data`: that other values change a run, and that a missing folder or file, a broken file, and a missing, unknown or unsound field are each named, with exit code 1. These runs all use the test values ([data](data.md)), by the helper `game`, so tuning the game breaks none of them. Those by `game_as_it_is` have the game's own: `the_games_own_params_run`, and the frame log's script, which is for measuring the real game. The tests with `--out` that draw need a GPU or a software graphics driver.
- `game/crates/sim/src/digest/tests.rs`: the hash's published values, equal runs, and one change to each part of the state.
- By hand: that no graphics device opens without `--out`, and exit code 1 with no driver, on macOS with the GPU denied: `sandbox-exec -p '(version 1)(allow default)(deny mach-lookup)(deny iokit-open)' target/debug/game --headless`, with and without `--out`.
- By hand: the exit codes of `cargo run -- --check assets`. And exit code 1 of a headless run, since the assets in the program are sound: in a scratch copy, with a wrong key in `Creature::new`, and with a kinematics file that doesn't parse.

## Changes

- 2026-12-27: a state dump has `stamina` and `is_refused` ([combat](combat.md#changes)).
- 2026-12-27: a state dump has `turn` ([kinematics](kinematics.md#changes)).
- 2026-12-26: a state dump has `ledge`.
- 2026-12-26: `--hold` takes `grab`.
- 2026-12-26: `--test-scene` takes `pen` too ([debug-tools](debug-tools.md#changes)).
- 2026-12-26: the tests play a script of a miss, a parry and a fall too ([combat](combat.md#changes)). The one of a parry was written in its test before.
- 2026-12-25: `--test-scene` takes `crawl` too ([debug-tools](debug-tools.md#changes)). The help goes on in a new line for it.
- 2026-12-25: the digest covers whether a fallen body [crawls](combat.md#changes). The examples have nobody down, so theirs are the same.
- 2026-12-25: the digests in the examples are new, since `Creature` has a `fallen` ([combat](combat.md#changes)). A dump can say `GettingUp`, and `Falling(left: 0)` for a creature with no room to get up.
- 2026-12-25: a dump says that a strike was parried, and what a parry met: `is_parried` and `met` in `move` ([combat](combat.md#changes)). Nothing parries yet, so no dump has either.
- 2026-12-25: `--test-scene` takes `duel` too ([debug-tools](debug-tools.md#changes)).
- 2026-12-25: the digests of runs with a dummy are new, since `Dummy` has a new field ([combat](combat.md#changes)). Those in the examples have none, and are the same.
- 2026-12-25: the test of a swing by a script allows for a [miss](combat.md#changes), which pushes the player and can end the swing.
- 2026-12-25: `--test-scene` takes `brink` too ([debug-tools](debug-tools.md#changes)).
- 2026-12-25: a dump says how a creature is pushed and which state of [balance](combat.md#changes) it is in. A line in which nobody is pushed or off balance is the same as before, and so are the digests.
- 2026-12-25: the digests in the examples are new, since `Creature` has a `balance` ([combat](combat.md#changes)).
- 2026-12-25: the digests in the examples are new, since `KinematicsData` and `LegSet` have new fields ([kinematics](kinematics.md#changes)).
- 2026-12-25: two tests of the axe no longer break when the owner tunes it. The picture of a picked slot is compared wherever the axe reaches, and the dummy's `hp` with the damage in the files. Tried with a `length` of 0.5, 0.8, 0.9 and 1.0, the axe held higher and further out, a `damage` of 0 and 90 and a `weight_index` of 0.7.
- 2026-12-25: a dump says how much `hp` each creature has, and what its strike has [hit](combat.md#changes). The digests are the same.
- 2026-12-25: the digests in the examples are new, since the player stands in the [stance](combat.md#changes) of its axe.
- 2026-12-25: a dump says which way each creature faces, what it holds and which [move](combat.md) it is in. The fields that were there, and the digests, are the same.
- 2026-12-25: the digests in the examples are new, since `Creature` has a new field ([combat](combat.md#changes)).
- 2026-12-25: the digests in the examples are new, since `Actions` has new fields ([main-loop](main-loop.md#changes)).
- 2026-12-25: a dump and the digest have every creature of the instance ([combat](combat.md#changes)). With only the player they are the same as before.
- 2026-12-25: the digests in the examples are new, since `Creature` has new fields ([movement](movement.md#changes)).
- 2026-12-25: the examples have the mouse on the first hotbar slot, where a new player's axe is now ([items](items.md#changes)). The digests in them are new too.
- 2026-12-25: a menu screen is opened on the stack and drawn by `draw_frame`, as in the window ([menus](menus.md)). The pictures are the same.
- 2026-12-25: what `--click` prints has no `Tooltip` any more, only what the click did ([menus](menus.md)).
- 2026-12-24: `--out` (`headless-render-frame`) is finished. The owner compared a picture of a new instance with the running game.
- 2026-12-24: added `--data DIR` ([data](data.md)). The end-to-end tests run with the test values.
- 2026-12-23: added `--seconds` and `--no-vsync`, for the window only ([debug-tools](debug-tools.md#the-frame-log)). `whole_number` checks its lowest number itself.
- 2026-12-23: a click on the inventory's Close button gives a picture of play, where it was an error ([menus](menus.md)).
- 2026-12-23: added `--overlay` ([debug-tools](debug-tools.md#the-overlay)).
- 2026-12-23: pictures of menu screens are complete. Today's two screens were saved and looked at. Not compared with the running game: no key opens the inventory there.
- 2026-12-23: added `--click`. Pictures of the axe taken from its slot, of one put into the hotbar and of the play button's click were looked at. In a scratch copy, a wrong key for the inventory's window skin gave a message and exit code 1.
- 2026-12-23: added `--press`. The main menu's button pressed was looked at.
- 2026-12-23: added `--item`. A picture with an axe in three slots and one held by the mouse was looked at.
- 2026-12-23: added `--screen` and `--mouse`. The inventory with the axe's tooltip, and the main menu with its button normal and hovered, were saved and looked at.
- 2026-12-23: added `--list-screens`.
- 2026-12-23: added `--script` ([debug-tools](debug-tools.md)).
- 2026-12-23: added `--camera`. Pictures of the first scene centred at 10,8 and at 44,12, where its wall at x = 45 shows, were looked at.
- 2026-12-23: added `--out`. Pictures of a new instance and of six test scenes were looked at: the ground, the walls, the player's body and the prompt are where the dump says.
- 2026-12-23: added `--test-scene`, for a headless run and for the window ([debug-tools](debug-tools.md)).
- 2026-12-23: the headless run is complete. By hand on macOS: 600 ticks with a line for each were identical in a debug and a release build, walking right and jumping left. A run also worked with the window server and the GPU denied to it (`sandbox-exec`). Not tried: a real SSH session, Linux or Windows.
- 2026-12-23: a headless run whose instance can't be made prints why and exits with code 1. Checked by hand in a scratch copy, both ways.
- 2026-12-23: added `--hold`.
- 2026-12-23: added `--every`.
- 2026-12-23: added `--headless`, `--ticks` and `--help`. Two options that don't go together are an error, and so is an option where another's value should be.
- 2026-12-23: added `Instance::digest`.
- 2026-12-23: created, with `args.rs` and `--check assets`.

## Gotchas

- Only one `Drawing` in a run or in a process: the sprites belong to the first `Painter`. So a unit test never opens one; the tests of whole pictures are in `game/crates/game/tests/headless.rs`.
- `quietly` relies on panics unwinding. With `panic = "abort"` in a profile, it would stop working.
- Never save a state's digest in a test or a file: a new field, or another system, changes it. Compare two runs.
- A command line with no options opens the game fullscreen. So a test that runs the program always passes `--headless` or `--help`, and what happens without them is tested in `args/tests.rs`.
- A headless run has one line on stderr from `generate_hills`, unless it is in a test scene.
