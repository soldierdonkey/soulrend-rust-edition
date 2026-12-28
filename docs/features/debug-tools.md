# debug-tools

Tools that show what the simulation is doing. Behaviour and what is built are in the spec: [debug-tools](../spec/debug-tools.md).

## Files

- `game/crates/sim/src/test_scenes.rs`: `TestScene`, and `TEST_SCENES`, the small maps that each ask one question
- `game/crates/sim/src/test_scenes/tests.rs`: its tests
- `game/crates/game/src/replay.rs`: `Replay`, the file's format, its checks and saving it, `Recording`, which makes one, and `Playback`, which plays one
- `game/crates/game/src/replay/tests.rs`: its tests
- `game/crates/render/src/overlay.rs`: `draw_overlay`, the overlay
- `game/crates/render/src/overlay/tests.rs`: its tests
- `game/crates/sim/src/scene.rs`: `SceneMap::solid_tiles_near`, the tiles it outlines (it belongs to [world](world.md))
- `game/crates/game/src/in_game.rs`, `game/crates/game/src/in_game/tests.rs`: where the overlay is drawn; where a tick is recorded or played, and the tests that record one and play it back (they belong to [main-loop](main-loop.md))
- `game/crates/game/src/app.rs`, `game/crates/game/src/runtime.rs`: when a recording starts, ends and is saved, whether the overlay is on, and when frame times are taken and printed (they belong to [main-loop](main-loop.md))
- `game/crates/game/build.rs`: names the build a replay was recorded with
- `game/crates/game/tests/scripts/jump_the_gap.ron`: a script, which the tests play
- `game/crates/game/tests/scripts/axe_overhead.ron`: a script of a hit (it belongs to [combat](combat.md))
- `game/crates/game/tests/scripts/axe_miss.ron`: a script of a miss (it belongs to [combat](combat.md))
- `game/crates/game/tests/scripts/axe_parry.ron`: a script of a parry (it belongs to [combat](combat.md))
- `game/crates/game/tests/scripts/axe_fall.ron`: a script of a fall (it belongs to [combat](combat.md))
- `game/crates/game/tests/scripts/out_of_stamina.ron`: a script of swings until no stamina is left (it belongs to [combat](combat.md))
- `game/crates/game/tests/scripts/turn.ron`: a script of turns (it belongs to [kinematics](kinematics.md))
- `game/crates/game/tests/scripts/frame_log.ron`: a script to measure the frame time with
- `game/crates/game/src/frame_log.rs`: `FrameLog`, the frame times of a run and their summary
- `game/crates/game/src/frame_log/tests.rs`: its tests
- `game/crates/render/src/window_surface.rs`: `WindowSurface::show`, which measures the wait for the display (it belongs to [rendering](rendering.md))
- `game/crates/sim/src/player/actions.rs`: `Actions`, as a replay stores them (it belongs to [movement](movement.md))

The Period key's printout has no file of its own. Its flag is in [data](data.md)'s `debug.rs`.

## How it works

`test_scenes::get` finds a `TestScene` by name. `TestScene::scene` makes a `Scene` from its rows of characters, and `Instance::in_test_scene` ([world](world.md)) puts a new player at its start, and the dummy that its `dummy` describes, if it has one ([combat](combat.md)). With `starts_down`, `Creature::lie_down` then makes each a limp body. A test that needs only the map calls `TestScene::map`.

`--test-scene NAME` is parsed in `args.rs` ([headless-render](headless-render.md)), which looks the name up, so an unknown one is a bad command line. The scene goes to `headless::run`, or to `app::run`, whose first `Runtime` is then started by `Runtime::start` ([main-loop](main-loop.md)).

To follow a walk into the wall, a line every 10 ticks:

```
cargo run -q -- --headless --test-scene wall --ticks 30 --every 10 --hold right
```

To add a scene: an entry in `TEST_SCENES`, a test that answers its question, in `game/crates/sim/src/movement/tests.rs` if it is about movement, its name in `USAGE` and in the tests that list the names (they fail until it is there), and a row in [the spec's table](../spec/debug-tools.md#test-scenes).

### Replays

`Playback::load` reads a file ([the format](../spec/debug-tools.md#replays)). `Replay::parse` reads the version alone first, so a file of another version is refused by its version and not by a field that this one doesn't know. `Replay::check` finds what parses but can't be played.

`Playback::instance` makes what the replay starts from, and each `Playback::step` runs one tick of it, by `sim::step`, up to `Playback::end`. `headless::run` gives `simulate` that step in place of the one for `--hold` ([headless-render](headless-render.md)).

In the window, `app::run` reads the file and `Runtime::play` puts the `Playback` in `InGameState::tape`. `read_inputs` then leaves the `Actions` alone, and `advance` calls `Playback::step` in place of `sim::step`. It is the `Actions` that are replaced and not the `Inputs`, so E, Escape and the debug keys work. When `script_is_over`, `App` ends the event loop.

With `--record`, `app::run` checks the file and sets `Runtime::recording`, so `Runtime::start` gives each instance a `Recording`. `advance` tells it the `Actions` just before `sim::step`, with the presses that `clear_presses` takes out afterwards. Every change of state goes through `Runtime::enter`, which puts the `Replay` in `Runtime::finished`. `App::save_recording` writes it after the frame, when the loop ends (`exiting`), and when a frame panics.

A screen swaps slots by `InGameState::swap_with_mouse`, which records the swap, or ignores it while a script plays. `Playback` makes a replay's swaps after the tick they follow.

`BUILD` in `replay.rs` is set by the build script, which hashes the files in its `SOURCES` ([the build](../spec/debug-tools.md#the-build)). Cargo runs it only when one of them has changed.

To try a jump, copy `jump_the_gap.ron` and run it with a line every 10 ticks:

```
cargo run -q -- --headless --script crates/game/tests/scripts/jump_the_gap.ron --every 10
```

### The overlay

`InGameState::draw` calls `draw_overlay` last, if `Runtime::overlay` is set, with the same creatures, from `Creature::between`, that the bodies and the view are drawn from. It places everything with `view_corner` and `to_canvas`, as `draw_scene` and `draw_creature` do, so it lines up with both. The tiles come from `SceneMap::solid_tiles_near`, which `handle_collisions` itself uses, once for each axis. It takes the `Instance` by `&`, so it can't change it.

`--overlay` sets `Runtime::overlay`, in `first_state` for the window and in `headless::run` for a picture. Comma changes it in `draw_state`'s arm for play. That reads the `Inputs` and never the `Actions`, so a recording doesn't have it and a script doesn't stop it. To see why a walk stops:

```
cargo run -q -- --headless --test-scene wall --hold right --overlay --out target/headless/wall.png
```

`draw_overlay` goes over `Instance::creatures`, so another kind of creature needs nothing here. `outline_tiles` outlines the tiles near one, `outline_body` its hitbox, its velocity and its push, `draw_swept` the area of its strike, by the same `EdgePlace::way` as the hits, `outline_part` a part that was hit, and `numbers_of` gives its lines on the panel: what is to be shown of each creature goes there.

### The frame log

`OpenGame::frame` takes the time at a frame's start and once it is shown, and gives both to `FrameLog::add`, measured from the start of the first frame, with the `Parts` that `draw_frame` returns. `WindowSurface::show` returns how long it waited, or `None` if the frame wasn't shown. `FrameLog` reads no clock, so its tests make up the times. `App`'s `exiting` prints `FrameLog::summary`, after it has saved the recording. What the rows mean is in [the spec](../spec/debug-tools.md#the-frame-log).

`--seconds N` goes from `Args::seconds` to `App`, which ends the event loop after the frame in which they are up, as at a script's end. How to measure is [below](#frame-times). `frame_log.ron` runs over the hills of a new instance for 31 seconds, so `--seconds 30` ends it.

`--no-vsync` goes from `Args::no_vsync` to `Gpu::with_surface`, where `choose_present_mode` in `window_surface.rs` picks a mode that doesn't wait. It isn't wgpu's `AutoNoVsync`, which keeps vsync without saying so if there is nothing else.

To add a row, add its name to `ROWS` and its time to the array in `FrameLog::add`.

## Config / tunables

| Key | File | Default | Effect |
| --- | --- | --- | --- |
| `VELOCITY_LINE_TIME` | `game/crates/render/src/overlay.rs` | 0.2 s | How far ahead the lines of the velocity and the push reach: 1.8 blocks for a walk, 5.6 for a jump, 2 for the axe's hit |
| `LINE` | `game/crates/render/src/overlay.rs` | 2 canvas pixels | The thickness of every line |
| `PANEL` | `game/crates/render/src/overlay.rs` | 0, 96 | The numbers' corner, under the prompt |
| `PANEL_WIDTH` | `game/crates/render/src/overlay.rs` | 320 canvas pixels | The panel's least width, so it keeps still while the numbers change. What came of a parry can make it wider |
| `TEXT_SCALE` | `game/crates/render/src/overlay.rs` | 0.5 | How large the numbers are beside other text, so that the panel stays clear of the bodies in the test scenes |
| `PADDING` | `game/crates/render/src/overlay.rs` | 10 canvas pixels | The space around the numbers |
| `SKIPPED` | `game/crates/game/src/frame_log.rs` | 1 s | How much of a run's start the frame log leaves out |
| `SWING_EVERY` | `game/crates/sim/src/test_scenes.rs` | 120 ticks | How long from one swing of the dummy in `duel` and in `pen` to the next |

The overlay's colours are constants beside them. `VERSION` in `replay.rs` is the replay format's version. The maps are sized from the player's body and [movement](movement.md#config--tunables)'s numbers.

## Tests

- `test_scenes/tests.rs`: every map is a full rectangle that fills the view, names are unique, the player starts clear of solid tiles, on the ground except in `corner` and `crawl`, and a scene's dummy stands clear of them too, in view and facing the player. Only those in `duel`, `pen` and `shaft` swing, and what they hold has a strike. Their maps and those of `crawl` and `rough` have a wall at each end. In `crawl` the dummy gets out by itself, the player by A or D and not without a key, and a run twice gives the same digests.
- [movement](movement.md#tests)'s tests answer each scene's question, and [combat](combat.md#tests)'s those of `dummy`, `brink`, `duel` and `pen`. That of `crawl` is in `test_scenes/tests.rs`.
- [headless-render](headless-render.md#tests)'s and [main-loop](main-loop.md#tests)'s cover `--test-scene`: the parsing, a headless run, and the window's first state.
- `replay/tests.rs`: what may be left out, how long an input and a press last, a pick among them, the end of a replay, another version, another build, a different end, when a swap is made, what a recording is written as, that it reads back the same, and the message for each kind of bad file.
- `game/crates/game/tests/headless.rs`: `jump_the_gap.ron` lands on the far side, and without its jump falls in; `frame_log.ron` stays on the map, crosses at least 60 blocks of it and is longer than 30 seconds; a file that can't be read is named, with exit code 1.
- [main-loop](main-loop.md#tests)'s cover a script in play: it ends as it does headless, whatever the frame times and the keys held; and Escape. They cover recording too: play at uneven frame times, with a tap on W, dashes, a pick, three slot swaps, one of them after the last tick, and an end on a dash, is saved to a file that plays back to the same digest; the last instance replaces the file; Escape ends a recording; a click on the inventory screen is in it; and a recording made with the inventory open plays back to the same digest.
- `overlay/tests.rs`: where the outlines of a standing player and its ground are, of a wall, the colour in the air, the places and lengths of the two lines, the hitbox where the player is drawn between two ticks, all of that for a dummy too, the player's hitbox over a dummy's, nothing of a creature in another scene, the area of a strike, the part that was hit where it is drawn and turned as it is, and the numbers, those of a move, of a parry and of balance too, and their panel. All but the numbers' text need a GPU or a software graphics driver.
- [main-loop](main-loop.md#tests)'s `frame/tests.rs`: with the overlay and without, the same input gives the same digest after each frame, at two frame rates, and another picture; the hitbox moves with the drawn player; and Comma turns it on and off, in play and in a script, does nothing in a menu, holds for the next instance and isn't recorded. They need a driver too. `app/tests.rs`: the window starts with it only if asked.
- `game/crates/game/tests/headless.rs`: `--overlay` changes the picture and not the dump, and the prompt is as without it.
- By hand: files that those tests recorded, in a new instance and two test scenes, each 290 ticks, were played with `--headless --script`. The digests were the same, with no warning.
- `frame_log/tests.rs`: the percentile, the mean and the slowest; that the first second and the time the window was hidden are left out; that waiting isn't work; the parts and what is left; and the summary's whole text, from made-up times.
- [main-loop](main-loop.md#tests)'s `frame/tests.rs`: a menu has no time for ticks or a scene, and play has both. It needs a driver.
- Not tested, since they need the window: the close button, Cmd+Q, saving after a panic, the window closing at a script's end or after `--seconds`, and the frame times being taken and printed.
- By hand: the build script. With nothing changed, `cargo build` doesn't run it and compiles nothing. It takes 10 ms. A comment added in `sim` changed `BUILD`, and taking it out brought the old one back. A change to `render`, to `main.rs` or to a test in `sim` didn't, and a release build has the same one.
- By hand: each scene headless, with a line for every tick, in Changes.

## Frame times

The target is in [the spec](../spec/debug-tools.md#the-target). To measure, plug the Mac in, turn off Low Power Mode, close heavy apps and leave the mouse and keyboard alone. From `game/`, once the owner has agreed:

```
cargo build --release
./target/release/game --script crates/game/tests/scripts/frame_log.ron --seconds 30 --no-vsync | tail -n 10
```

If a figure is near the target, run it three times: something else may have been busy.

By the owner on 2026-12-24, at `094e00b`: one run of each kind, on an Apple M3, window 2940x1846, release build. In ms:

| Row | Vsync mean | Vsync 99% | Vsync slowest | No vsync mean | No vsync 99% | No vsync slowest |
| --- | --- | --- | --- | --- | --- | --- |
| `frame` | 16.667 | 16.779 | 16.908 | 0.988 | 1.941 | 24.534 |
| `work` | 0.157 | 0.438 | 0.656 | 0.304 | 0.689 | 1.074 |
| `ticks` | 0.003 | 0.009 | 0.016 | 0.001 | 0.012 | 0.033 |
| `scene` | 0.014 | 0.024 | 0.046 | 0.023 | 0.073 | 0.151 |
| `screen` | 0.003 | 0.005 | 0.008 | 0.004 | 0.011 | 0.035 |
| `rest` | 0.138 | 0.402 | 0.602 | 0.276 | 0.633 | 0.991 |
| `wait` | 16.498 | 16.593 | 16.629 | 0.669 | 1.651 | 24.290 |

With vsync: 1740 frames, 0 not shown. Without: 29137 frames, 11 not shown. The slowest frame without vsync was almost all `wait`, so it wasn't the game's own work.

On 2026-12-26, at `0aaa588`, with tiles of 32 pixels and about 15 times as many of them in view: one run without vsync, with the same window and build. The Mac was busy with other things, so these may be high. In ms:

| Row | Mean | 99% | Slowest |
| --- | --- | --- | --- |
| `frame` | 1.432 | 1.888 | 17.500 |
| `work` | 0.653 | 1.139 | 1.567 |
| `ticks` | 0.002 | 0.026 | 0.066 |
| `scene` | 0.191 | 0.297 | 0.380 |
| `screen` | 0.026 | 0.050 | 0.095 |
| `rest` | 0.434 | 0.853 | 1.185 |
| `wait` | 0.759 | 1.309 | 16.735 |

20255 frames, 0 not shown. Both targets are met. `work` is about twice what it was, and the slowest frame was again almost all `wait`.

## Changes

- 2026-12-28: added the test scene `shaft`, and the scripts `jump_between_ledges.ron` and `shaken_on_a_ledge.ron` ([movement](movement.md#changes)).
- 2026-12-27: the overlay shows each creature's stamina, on a panel 448 pixels wide where it was 320. Added the script `out_of_stamina.ron` ([combat](combat.md#changes)).
- 2026-12-27: added the script `turn.ron` ([kinematics](kinematics.md#changes)).
- 2026-12-26: added the test scene `ledge`, and the script `climb_a_ledge.ron` in it.
- 2026-12-26: scripts and recordings have the held `grab`.
- 2026-12-26: added the test scene `rough`, a long crossing at the new scale, to try the walk, the jump and the ledge climb in. Looked at in headless pictures of all of it.
- 2026-12-26: the test scenes are twice as large, for a body twice as large ([rendering](rendering.md#changes)), and fill the wider view. The overlay's lines and numbers are half as large, so the panel stays clear of the bodies.
- 2026-12-26: added the test scene `pen`, with a wall close behind the player and a ledge close behind a dummy that swings ([combat](combat.md#changes)). Played headless, and looked at in pictures. The first swing sends a player who stands still into the wall, and they fall. With D held for 21 to 33 ticks they stop past the dummy, near the ledge, and one hit or two take them into the pit. They get out by a jump. A swing, a parry, a swing and a parry from there take the dummy to the wall, where the last parry makes it fall, 4.6 seconds after the start. From the other side a swing and three parries take it over the ledge, after 7. With a made-up player who looks before each press, it was at the wall in 34 of 40 runs, half of the times within 9 seconds, and over the ledge in all 40, half within 6. With the ground a block shorter there was hardly room to turn to the dummy from the ledge. The other scenes are the same. Not checked in the running game.
- 2026-12-26: the test of which dummy swings goes by `SWING_EVERY` ([combat](combat.md#changes)). The scenes are the same.
- 2026-12-25: added the test scene `crawl`, a gap one block high with the player and a dummy lying in it, and `TestScene::starts_down` ([combat](combat.md#changes)). An axe never pushes a body into such a gap, so they start there. Played headless: the dummy is up at the right end after 138 ticks. The player is up at the left end after 161 with A held and at the right one after 361 with D, and lies still with no key. The other scenes are the same.
- 2026-12-25: the overlay says how long a [fallen](combat.md#changes) body still has to lie, and `Getting up` while it does.
- 2026-12-25: the overlay's `move` line says what came of a [parry](combat.md#changes), or which rule failed, and of a strike that it was parried. Nothing parries yet, so no picture has either.
- 2026-12-25: the dummy in `duel` turns to the player as it starts each swing ([combat](combat.md#changes)), so one that has passed them no longer goes on to the left wall by itself. The map is the same: a player can still lead or drive the dummy to either end in minutes.
- 2026-12-25: added the test scene `duel`, where the dummy swings back every 120 ticks ([combat](combat.md#changes)). It is 160 blocks wide, since each miss takes the dummy 0.44 blocks on. Played headless for 12 minutes: with nobody in its way it is at the left wall after 7.5, and with a player who only stands there not before the end. The other scenes are the same.
- 2026-12-25: the spec says why the push's line ends about where the push will carry the body. The line is the same.
- 2026-12-25: added the test scene `brink`, with a ledge and a wall behind the dummy, for hits that push ([combat](combat.md#changes)). Played headless with the axe: the first hit takes the dummy to the edge, and the second over it, two blocks down and into the wall, where it falls. The other scenes are the same.
- 2026-12-25: the overlay shows how each creature is [pushed](combat.md#changes), as a blue line, and its state of balance. They take the place of `is_grounded`, which the hitbox's colour says, so the panel is as high as before. It is 40 canvas pixels wider, for the longest line. Looked at in headless pictures of a hit and of the fall after four. Without the overlay no picture changed. Not checked in the running game.
- 2026-12-25: a test fails if the outline of a part that was hit turns the wrong way. The overlay is the same.
- 2026-12-25: the overlay shows the area that a strike has swept, the part it hit and each creature's `hp` ([combat](combat.md#changes)). Looked at in headless pictures: the swing at a dummy through each active tick, facing each way, from close, from as far as the axe reaches, and a miss. Without the overlay no picture changed. Not checked in the running game.
- 2026-12-25: the test scene `dummy` asks about a swing too ([combat](combat.md#changes)). The scene is the same.
- 2026-12-25: the overlay's numbers have the phase and the tick of the [move](combat.md#changes) that each creature is in. Looked at in headless pictures of a swing at a dummy. Not checked in the running game.
- 2026-12-25: added the script `axe_overhead.ron`, a swing at the dummy ([combat](combat.md#how-it-works)).
- 2026-12-25: added the test scene `dummy`, and `TestScene::dummy`, a dummy's start ([combat](combat.md#changes)). The other scenes have none, and 24 runs and 23 pictures were the same before and after.
- 2026-12-25: the overlay has every creature in the player's scene, not only the player ([combat](combat.md#changes)). With only the player no pixel changed. Not checked in the running game.
- 2026-12-25: a replay's `actions` can have `pick`, a hotbar slot ([items](items.md#changes)). The version is still 1, since an older file means what it did.
- 2026-12-24: a recording can be made with the inventory open, and E works while a script plays ([menus](menus.md)). The format is the same.
- 2026-12-24: the frame log (`debug-tools-frame-log`) is finished, and [a target](../spec/debug-tools.md#the-target) is agreed. The owner ran it: the window closes by itself, the summary prints, and `--no-vsync` goes past the display's pace on macOS.
- 2026-12-24: the overlay (`debug-tools-overlay`) is finished. The owner checked it, and `--test-scene`, in the running game.
- 2026-12-24: replays (`debug-tools-replays`) are finished. The owner recorded and played them in the running game.
- 2026-12-24: `--script` can play one input with other params, by `--data` ([data](data.md)). `--record` can't go with it.
- 2026-12-23: added `--no-vsync`.
- 2026-12-23: added `--seconds N`, and the script `frame_log.ron`. The script was played headless with a line every 60 ticks: the player goes from x 4 to 74, back to 18, to 72 and to 44, on the map all the way.
- 2026-12-23: the frame times are split into the ticks, the scene, the screen and the rest.
- 2026-12-23: the game prints its frame times when it closes. Only the arithmetic and the text are tested: nobody has seen it print yet, and no frame time has been measured.
- 2026-12-23: Comma turns the overlay on and off in play. Tested by the frames the window draws, not by opening it.
- 2026-12-23: added the overlay and `--overlay`. Pictures of `wall`, `gap`, `corner`, `edge`, `ceiling` and a new instance were looked at: the outlines fit the body and the tiles, the line points the way the body moves, and the numbers are readable and are the dump's. Not checked in the running game.
- 2026-12-23: replays are built (`debug-tools-replays`).
- 2026-12-23: a replay has the slot swaps too.
- 2026-12-23: added `--record PATH`. Tested by the calls the window makes, not by opening it.
- 2026-12-23: `--script` works in the window too. Tested by the calls the window makes, not by opening it.
- 2026-12-23: a replay can name the build it was recorded with, and another one is a warning.
- 2026-12-23: added `--script PATH` for a headless run. `jump_the_gap.ron` was played with a line every 10 ticks: it leaves the ground on tick 10 and is on the far side by tick 70.
- 2026-12-23: the test scenes (`debug-tools-test-scenes`) are finished. Not checked in the running game: `--test-scene` opening the window in play.
- 2026-12-23: added `--test-scene NAME`. Each scene was run headless with `--every 1`. `flat`: a jump rises to y = 3.34 and lands on tick 60, 6.9 blocks on when walking. `wall`: stops at x = 11 on tick 26. `step`: a walk stops at x = 9, and a jump lands on top on tick 54. `gap`: a walk falls in on tick 17, and a jump lands on the far side at x = 11. `ceiling`: the jump stops at y = 5 on tick 8, and is down on tick 26, not 60. `corner`: lands on tick 40, pushing the wall or not. `edge`: walks off on tick 35 and falls on.
- 2026-12-23: created, with the test scenes. The tests of [movement](movement.md#tests) run in them.

## Gotchas

- Print what comes at the end of a run in `exiting`, since `app::run` doesn't return after Cmd+Q on macOS. Don't use `println!` there: it panics if nothing reads stdout any more.
- The frame log keeps 32 bytes for every frame, until the game closes.
- Anything new that changes the instance outside `sim::step` has to be recorded and played, as `InGameState::swap_with_mouse` is.
- Ctrl+C loses a recording: catching it needs a new dependency.
- Change `Runtime::current_state` by `Runtime::enter`, or its recording is lost.
- A new source of a run's behaviour outside `data`, `sim` and the assets goes in `SOURCES` in `build.rs`.
- A change to a test in `data` or `sim` makes cargo compile `game` again too, about a second, since cargo watches the whole folder for the build script.
- A new field of `Actions` needs `skip_serializing_if`, so that a file leaves it out while it isn't asked for. If it is a press, it goes in `clear_presses` too.
- After a change to movement or to the hills, `frame_log.ron` plays another run, so its frame times don't compare with older ones.
- Raise `VERSION` in `replay.rs` when an old file would mean something else.
- The test scenes are sized for the values that tests use ([data](data.md)). Look at the scenes again when `movement.gravity`, `movement.walk_speed`, `movement.jump_speed` or the player's size changes much in the game: a shorter jump could miss the far side of `gap` or not reach the roof in `ceiling`.
