# debug-tools

## Summary

The debug tools are the scenes, replays, overlay and logs that show what the simulation is doing.

## Decisions

- The Tick row in [decisions](../decisions.md#decisions).
- The Headless formats row in [decisions](../decisions.md#decisions).

## Model

- **The debug flag** (`data`): `debug_frame()`, true for the frame in which Period was pressed.
- **`TestScene`** (`sim`): a name, the question it asks, a small map, the player's starting position, the [dummy](combat.md#the-dummy)'s start if there is one, and whether everyone in it starts [down](combat.md#falls) (`starts_down`).
- **The overlay** (`render`): `draw_overlay`, which draws an `Instance`'s collision state over play. `Runtime::overlay` (`game`) says whether it is on.
- **`Replay`** (`game`): a version, a scene, a tick count, and `Actions` at the ticks where they change. **`Recording`** makes one, and **`Playback`** plays one.

## Behaviour

### The debug printout

Period prints this frame's debug output to stdout: the player, window sizes, tooltip text, and a click on a slot in that frame, with the two slots it swaps.

### Test scenes

Small maps built for one question each. They are in `sim`, so that tests, headless runs and the window share them.

`--test-scene NAME` starts in one: with `--headless` it is what the run steps ([headless-render](headless-render.md#a-run)), and without, the window opens in play with no menu first ([main-loop](main-loop.md#start)). An unknown name is a bad command line, and the message lists the scenes.

| Name | Question | Start |
| --- | --- | --- |
| `flat` | Does a body stay put, and how high and far does it jump? | (8, 12) |
| `wall` | Does a wall stop a walk? | (16, 12), 6 blocks from it |
| `step` | Does a step two blocks high stop a walk, and does a jump get onto it? | (12, 12), 6 blocks from it |
| `gap` | Does a jump clear a gap that a walk falls into? It is 7 blocks wide | (8, 12), 2 blocks from it |
| `ceiling` | Does a low roof cut a jump short? It is two blocks above the head | (18, 12), under it |
| `corner` | Does pushing a wall slow a fall, or count as ground? | (10, 2), in the air, touching a wall on its left |
| `edge` | What happens at the map's end? | (56, 12), 6 blocks from it |
| `dummy` | Does a swing hit a dummy, and does a walk pass through it? | (12, 12). The dummy is at (20, 12), so 6 blocks from it, and faces the player with an empty hand |
| `brink` | Does a hit push a dummy off a ledge, and into a wall? | (10, 12). The dummy is at (18, 12), as in `dummy`, with its back to the edge of a pit four blocks wide and four deep. Behind that is a wall |
| `duel` | What does a dummy that swings back do to the player? | (192, 12). The dummy is at (200, 12), 6 blocks away, with an axe, and [swings every 120 ticks](combat.md#the-dummy). The map is 320 wide, with a wall at each end |
| `pen` | What does a hit or a parry do with a wall or a ledge close behind? | (2.4, 12), with a wall 0.4 blocks behind. The dummy is at (6.6, 12), in reach, with an axe, and swings as in `duel`. The ground behind it ends at 12, at the edge of a pit like that in `brink`, with a wall on its far side. A body that falls into the pit gets up there. The player gets out by a jump, and the dummy never does, so to start again, run the command again |
| `crawl` | Does a fallen creature crawl out of a gap two blocks high? | (17, 12), under a roof from 12 to 32, with 2 blocks of air under it. The dummy is at (26, 12), with an empty hand. Both start [down](combat.md#falls), with no speed. The player is nearer to the left end, and the dummy to the right one. There is a wall at each end of the map |
| `rough` | Is rough ground pleasant to cross, and does the route matter? | (4, 26), at the left end. The map is 200 wide, with a wall at each end. From the left it has one-block steps, rises of 2 to 4 blocks, a valley, a tower, a pit and a long stair. Jumps cross all of it, both ways. A ledge of 6 to 8 blocks is a shorter way out of the valley, onto the tower and up from the right end, and over the valley platforms are a high way across |
| `ledge` | Which ledges can be caught and climbed, and which can't? | (18, 22), on the ground. To the right are ledges of 6, 8 and 9 blocks, each on top of the one before: the first two can be [climbed](movement.md#a-ledge), and the last is out of reach. To the left is one of 7, with 3 blocks of air under a roof: the player can hang from it, and not climb it |
| `shaft` | Can the player go up between two walls, and hold on through a light hit? | (14, 22), on the ground. To the right are two walls 7 blocks apart, with a way in under the left one. Holes in them make ledges with no room to climb: at heights of 7 and 13 on the right and 10 on the left. The top of the left wall, at 16, can be climbed. So the way up is by [jumps away](movement.md#a-ledge). To the left is a ledge of 6. The dummy is at (6.5, 22), below it, with a sword, and swings every 120 ticks as in `duel` |

The start is the top-left corner of the player's hitbox, in blocks. The maps are drawn in the code (`TEST_SCENES`): `#` is `test:grass`, which is solid, and `.` is `utility:air`. A map is at least 64 x 36 tiles, a little more than [the view](rendering.md#the-canvas): where the drawing is smaller, its last column goes on to the right and its last row goes on down. Apart from its scene, its start, its dummy and that everyone in `crawl` starts down, the instance is [a new one](world.md#a-new-instance), and the scene's name is its `scene_id`.

### Replays

A replay is a file with the `Actions` of a run. A script is a replay written by hand: the format is the same. `--record PATH` makes one from what is played in the window, and `--script PATH` plays one.

#### The format

This one jumps the gap (`game/crates/game/tests/scripts/jump_the_gap.ron`):

```ron
// Runs right, jumps the gap and stops on the far side.
(
    version: 1,
    scene: "gap",
    ticks: 90,
    inputs: [
        (tick: 1, actions: (direction: Right)),
        (tick: 10, actions: (direction: Right, jump: true)),
        (tick: 70), // Everything let go.
    ],
)
```

| Field | Meaning | Left out |
| --- | --- | --- |
| `version` | The format's version, 1. A file of another version is refused | an error |
| `build` | [The build](#the-build) it was recorded with | no warning about another build |
| `scene` | A [test scene](#test-scenes)'s name | a new instance |
| `ticks` | How many ticks it lasts | an error |
| `inputs` | A list of `(tick, actions)`, in the order of their ticks | nothing is asked for |
| `swaps` | A list of `(after, slot)`: the inventory slots exchanged with what the mouse holds, once `after` ticks have run | there are none |
| `digest` | [The digest](headless-render.md#the-digest) of the state after the last tick | the end isn't compared |

The fields of `actions` are those of [`Actions`](movement.md#model), and one that is left out isn't asked for: `direction` is `Left` or `Right`, `vertical` is `Up` or `Down`, `grab`, `jump`, `dash`, `strike` and `parry` are `true`, and `pick` is a hotbar slot from 0 to 8, as in `Hotbar(0)`: the key 1 is `pick: 0`.

- **Ticks count from 1.** The input for tick 10 goes to the step that ends with `tick` 10 in a [state dump](headless-render.md#the-state-dump).
- **An input is everything held from its tick on**, until the next input. It isn't a difference from the one before.
- **A slot** is `Hotbar(0)` to `Hotbar(8)`, `Inventory(0)` to `Inventory(17)`, `Armor(Head)`, `Armor(Chest)`, `Armor(Legs)`, `Armor(Feet)` or `Mouse`. A swap `after: 0` comes before the first tick.
- **A press counts for its own tick only**, as in play: `jump`, `dash`, `strike`, `parry` and `pick` need no input that ends them. The slot stays picked. `vertical: Up` is W held, which jumps again on each landing, and `grab: true` is left Shift held.
- **After `ticks`, everything is let go**, if `--ticks` makes the run longer. A lower `--ticks` doesn't cut it short.

A field with an unknown name, a tick out of order or past the end, an unknown scene, and a slot that doesn't exist, swapped or picked, are errors that say where they are.

A recording is written in the same way, with its `build` and `digest`.

#### Recording one

`--record PATH` saves what is played in the window, alone or with `--test-scene`. It starts with the instance, before its first tick, so the time in menus isn't in it. What each tick is given is recorded, not each frame, so the frame rate and stalls don't matter. A press between two ticks is in the tick that got it.

| The instance ends by | The recording |
| --- | --- |
| Escape, with no screen open | is saved at once, and the game stays open |
| closing the window, or Cmd+Q on macOS | is saved |
| a panic while a frame is made | is saved, and has the tick that panicked, but no `digest` if that tick wasn't finished |
| Ctrl+C in the terminal, or anything else that kills the program | is lost |

- **Slot swaps are recorded**, since a screen makes them between two ticks and they change the state. So a run can be recorded with the inventory open. That it was open isn't recorded: the keys it ignores are left out, so the file plays back to the same state.
- **One file:** the last instance played in a run replaces the one before.
- **The path** is relative to the current folder, and its folders are made. That the file can be written is checked before the window opens, and if it can't, no window opens. A file that is there is kept until there is a recording to replace it. A new one is empty until then.
- **On stderr,** a line says how many ticks were saved and where, or why they weren't, and at the end that nothing was played. A recording that wasn't saved makes the exit code 1, except after Cmd+Q on macOS.
- **Not with `--data`,** which is an error: a replay doesn't say which [params](data.md#trying-other-values) it was played with.

#### Playing one

`--script PATH` plays a replay, with `--headless` ([a run](headless-render.md#a-run)) or in the window, which opens in play with no menu first. The run ends with the replay, or at `--ticks` if that is later. The file is read before the window opens.

In the window it goes at the speed of play, and the frame rate changes nothing about it: each tick is given what the file says. The keys for play do nothing, and neither does a click on an inventory slot. The others still work: Period prints, Comma shows or hides the overlay, E [opens or closes the inventory](menus.md#a-screen-over-play) over the script, which goes on, Escape closes it, or with none open leaves for the instance manager, where the script is over and the game goes on as usual, and closing the window ends the game. At the script's end the window closes.

If the state after the replay's last tick doesn't have the `digest` in the file, there is a warning on stderr. The exit code is still 0. With [`--data`](data.md#trying-other-values), the same input is played with other params, so that warning is to be expected.

#### The build

A replay is exact on the build it was recorded with, on the same kind of machine. Played on another, it can end differently, so there is a warning on stderr, and the run goes on: whether a bug is gone after a fix is a good thing to ask of a replay.

The build is a hash, made when the game is compiled, of what decides how a run goes: the sources of `data` and `sim` without their tests, the assets, the dependencies' versions, the toolchain, the system and the processor. A change to drawing or menus is the same build, and so are debug and release.

### The overlay

Draws what the simulation knows over what it looks like, since a picture alone doesn't show why a body stopped. Comma turns it on and off in play. `--overlay` turns it on from the start in the window, or in the picture of `--out` ([the frame](headless-render.md#the-frame)).

| What | How it looks |
| --- | --- |
| The solid tiles near each creature | a cyan outline around each |
| Each creature's hitbox | a green outline on the ground, and an orange one in the air |
| The velocity | a yellow line from the middle of the hitbox. It ends where the body would be 0.2 s later at that speed, and isn't there at rest |
| The [push](combat.md#push) | a blue line just under the velocity's, by the same 0.2 s. On the ground a push carries the body as far in all as it would in `1 / ω` at full speed, which is 0.19 s for the player. So the line ends about where the push will carry the body: beside a wall, it shows what is coming |
| The area a [strike](combat.md#hits) has swept | magenta lines: the weapon's edge at the end of each tick so far, and the way of its two ends between them |
| Each part that a strike has hit | a red outline around it, turned with it |
| The numbers | `tick`, `hp`, `stamina`, `position`, `velocity` and `push`, as in [a state dump](headless-render.md#the-state-dump) but to three decimals, or one for `hp` and `stamina`. Beside `push` is the [state of balance](combat.md#the-states), such as `Perturbed`, or `Stumbling 33`, `Falling 16` or `Getting up 16` with the ticks that it lasts at least. And `move`: the phase and the tick of the [move](combat.md#moves) it is in, such as `Active 32`, or `none`. After them, in a [parry](combat.md#parries), comes what the last strike that met it came to, such as `Active 7, Parried`, or the rule that failed, such as `NotWorking`; and in a strike that was parried, `is parried`. White on a dark panel at the top left. The player's come first. Every other creature's follow, with its `name` in place of the `tick` |

Only creatures in the player's world and scene are in it, as only those are drawn. An outline is inside its box: its outer edge is the box's own. A creature's limbs can reach out of the hitbox, over a wall for example, and that is only how the body looks.

- **Which tiles.** The ones that `handle_collisions` would look at for a body where the creature is after the tick, on either axis ([movement](movement.md#interfaces)). That is up to a block around the hitbox, so a tile with an outline isn't always one that is touched. During the tick the body can have been a little further on, before it was put back, so that search can have reached one tile further. The tile that stopped it is always outlined.
- **A strike's area and hits** stay until its move ends, so that there is time to see them. The area stays where it was on the map, and the outline is on the part wherever it is now. The area is the one that hits go by, so it lies along the shaft and not along the blade.
- **Between two ticks.** The hitbox, the two lines from its middle and the part that was hit are drawn where the body is drawn, so they stay on it. The numbers, the colour, the tiles and the area are the last tick's. So the area is up to a tick ahead of the weapon. And for less than a tick, the box can be green a little above the ground it has just landed on.
- **What is over it.** The overlay is over the scene and every creature, and under the prompt, [the hotbar](menus.md#the-hotbar-in-play), [the bars](menus.md#the-bars-in-play) and any menu screen. In the overlay, all the tiles come first, then each creature's hitbox and its two lines, the player's last, then the areas, the parts that were hit, and the panel. It is drawn in play only.
- **It changes nothing.** The state, and so its digest, is the same with it and without.

Comma does nothing in the menus. Whether the overlay is on holds from one instance to the next, but not once the game is closed. The key isn't recorded, and works while a script plays.

`--overlay` can go with any option that opens the window. With `--headless` it needs `--out`, since nothing else is drawn. It can't go with `--screen`, `--list-screens` or `--check`.

### The frame log

When a run in the window ends, how long its frames took is printed on stdout. This is always on, in every build, and the summary says which build it was, whether vsync was on, and the window's size. For each row there is the mean, the 99th percentile and the slowest, in milliseconds, with when the slowest was, in seconds from the start of the first frame.

| Row | What it measures |
| --- | --- |
| `frame` | From one picture being shown to the next. This is the frame time: what the player gets |
| `work` | From the start of the frame to its picture being shown, without `wait`: what the game's own code took on the CPU |
| `ticks` | Reading the input and running the [ticks](main-loop.md#the-tick) that are due |
| `scene` | Drawing the scene, every creature in the player's scene and the debug overlay |
| `screen` | A menu; in play, the prompt, and the hotbar and the bars or the screen open over it |
| `rest` | What is left of `work`: sending the pictures to the GPU, and the window's input |
| `wait` | Waiting for the display, or the GPU, to have room for a picture |

- **`frame` and `work` answer different questions.** With vsync `frame` can't go below the display's own period, so code that got slower and still fits shows only in `work`. A stutter from outside the game's code shows only in `frame`.
- **The first second is left out,** counted from the start of the first frame. A frame counts if the one before it was shown after that second.
- **A frame counts only if it and the one before were shown.** The time that the window was hidden isn't a frame's. The summary says how many weren't shown.
- **The 99th percentile** is by nearest rank: of 200 times in order, the 198th. It is always a time that was measured. With fewer than 100 frames it is the slowest.
- **Each number is of its own row,** so the rows don't add up in the last two columns: the slowest `work` needn't be in the slowest `frame`.
- **`ticks`, `scene`, `screen` and `rest` are the parts of `work`.** A menu updates and draws in one call, so all of it is `screen`, and `ticks` and `scene` are 0. In play, what a click on an open screen does is in `screen` too.
- **The GPU's own time isn't in it.** `scene` is the cost of listing what to draw. Pictures are sent to the GPU, which draws them later. A GPU that can't keep up shows in `wait` and `frame`.

It is printed however the game is closed: the close button, Cmd+Q on macOS, the end of a script, or `--seconds`. A recording is saved first. After a panic or Ctrl+C there is nothing, and neither is there if the window never opened. A headless run has no frame times.

`--seconds N` closes the window by itself, N seconds after the first frame started, so that the same run can be measured twice. N is 2 or more, since the first second isn't measured. It counts real time, not ticks. With `--script` the first end that is reached closes the window. It can go with anything that opens the window, and is an error with `--headless`, `--check` or `--list-screens`.

`--no-vsync` shows each picture as soon as it can, in place of waiting for the display ([rendering](rendering.md#the-window)), so that `frame` says how fast frames can be made and not only that the display's pace was kept. It can go with what `--seconds` can. If the graphics driver has no way to do it, the game doesn't start, with exit code 1.

#### The target

In a release build on the owner's Mac, with `--no-vsync` and the script `frame_log.ron`:

- The 99% of `frame` stays under 16.7 ms, one [tick](main-loop.md#the-tick). Slower than that, the simulation falls behind.
- The 99% of `work` stays under 2 ms. That is about three times what it was when the target was set, so a run fails for a real slowdown and not by chance ([the figures](../features/debug-tools.md#frame-times)).

It takes over the screen for 30 seconds, so an agent asks the owner before each run.

## Interfaces

- **Reads:** the state `sim` holds, and a replay file.
- **Reads the clock:** the frame log only, in `game`. No time reaches `sim`.
- **Writes:** stdout, the canvas, and the replay file, which only `app.rs` writes. No tool changes the simulation: a run with the tools on ends as one with them off.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `VELOCITY_LINE_TIME` | `game/crates/render/src/overlay.rs` | How far ahead the lines of the velocity and the push reach | s |
| `LINE` | same | The thickness of the overlay's lines | canvas pixels |
| `PANEL`, `PANEL_WIDTH`, `PADDING` | same | The panel's corner, its least width, and the space inside it | canvas pixels |
| `TEXT_SCALE` | same | How large its numbers are beside other text (`text` in [the params](data.md#the-params-file)) | fraction |
| `SKIPPED` | `game/crates/game/src/frame_log.rs` | How much of a run's start the frame log leaves out | s |
| `SWING_EVERY` | `game/crates/sim/src/test_scenes.rs` | How long from one swing of the dummy in `duel` and in `pen` to the next | ticks |

## Edge cases

- **A player outside the view,** past the map's end, has no hitbox to see in the overlay. The numbers are still right.
- **At a map's top left** the panel can cover the player. It gets 100 canvas pixels longer with each other creature.
- **After Escape,** a script's window goes on as an ordinary game, which isn't recorded.
- **A new instance left at once** is still the last one played, so its recording replaces the one before.

## Deferred

- **How long the GPU takes to draw.** It needs wgpu's timestamp queries.

## Rationale

None.
