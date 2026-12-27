# headless-render

## Summary

The headless mode runs the game from the command line with no player, and writes what happened: the state as text, or a frame as a PNG. It exists so agents can see and check a change with no window. Which command to run for which change is in rule 7 of [AGENTS.md](../../AGENTS.md), and every part is in [the status table](#status).

## Decisions

- The Workspace row in [decisions](../decisions.md#decisions).
- The Headless frame and Headless formats rows in [decisions](../decisions.md#decisions).
- The Canvas row in [decisions](../decisions.md#decisions).

## Model

- **`Args`** (`game`): the parsed command line, for the window and headless alike. `Args::check_keys` finds the keys in it that no registry has, once the assets are parsed.
- **What a run starts from** (`sim`): a new `Instance`, or a named `TestScene` ([debug-tools](debug-tools.md#test-scenes)).
- **A script** (`game`): a replay's `Actions`, one entry per change ([debug-tools](debug-tools.md#replays)).
- **The state dump** (`game`): what a run prints ([below](#the-state-dump)).

## Behaviour

### Status

Update this table in the commit that builds each part. Commands run from `game/`, and so do the relative paths in them.

| Part | Command | Needs a display | Status |
| --- | --- | --- | --- |
| Check the assets | `cargo run -- --check assets` | no | built ([data](data.md#the-check)) |
| Run the simulation | `cargo run -- --headless --ticks N --every N --hold KEYS` | no | built ([a run](#a-run)) |
| Run it in a test scene | the same, with `--test-scene NAME` | no | built ([debug-tools](debug-tools.md#test-scenes)) |
| Save a frame | the same, with `--out PATH`, and `--camera X,Y` to look elsewhere | no, but a graphics driver | built ([the frame](#the-frame)) |
| Play a script | the same, with `--script PATH` | no, but as a frame with `--out` | built ([debug-tools](debug-tools.md#replays)) |
| Save a menu screen | `cargo run -- --headless --screen KEY --mouse X,Y --out PATH`, with `--item SLOT=KEY`, and `--press` or `--click` | as a frame | built ([a menu screen](#a-menu-screen)) |
| List the menu screens | `cargo run -- --headless --list-screens` | no | built ([a menu screen](#a-menu-screen)) |
| Draw the debug overlay | the frame's, with `--overlay` | as a frame | built ([debug-tools](debug-tools.md#the-overlay)) |
| Try other params | a run, a frame, a script or a menu screen, with `--data DIR` | no, but as a frame with `--out` | built ([data](data.md#trying-other-values)) |
| Measure the frame time | `cargo run --release -- --script PATH --seconds N`, with `--no-vsync` | **yes**: it isn't headless, and takes over the screen | built ([debug-tools](debug-tools.md#the-frame-log)) |

### Checking the assets

`--check assets` prints each problem on a line of stdout: the key, the file, the problem, and the closest keys if one is missing. What it looks for is in [data](data.md#the-check). How many there are goes to stderr.

### A run

1. The command line is parsed before any window exists, and a headless run never opens one.
2. `data::assets::init` runs. A file that doesn't parse is a warning on stderr.
3. A new instance is made ([world](world.md#a-new-instance)), in a [test scene](debug-tools.md#test-scenes) with `--test-scene NAME`, and stepped `--ticks` times with no clock, by the same `sim::step` as the window, with empty `Actions`, those that `--hold` holds, or a script's.
4. The dump of the state it ends in goes to stdout. With `--out PATH`, the last tick is then drawn and saved ([the frame](#the-frame)).

With `--every N`, each tick that N divides is dumped as well, starting with tick 0, so a path can be followed. The last tick is always the last line, once.

`--hold` takes `left`, `right`, `up` (which jumps), `down` and `grab`, with commas between them, and holds them from the first tick to the last. Opposite directions are an error. A dash, a strike, a parry or a pick can't be held: it is a press, so it takes a script.

`--ticks 0` prints the new instance as it is made. `--script PATH` plays a [replay file](debug-tools.md#replays), which has its own scene and input, so it can't go with `--test-scene` or `--hold`. The run ends with it, or at `--ticks` if that is later.

`--record`, `--seconds` and `--no-vsync` are for the window only, so with `--headless` they are errors.

An option that only a headless run has is an error without `--headless`, and `--camera` is one without `--out`. `--overlay` is for the window too, but with `--headless` it needs `--out`.

### The state dump

One line, with these fields:

| Field | Meaning |
| --- | --- |
| `scene` | The `scene_id` of the scene the player is in |
| `tick` | How many times the instance has been stepped |
| `digest` | [The digest](#the-digest), as 16 hexadecimal digits |
| `creatures` | For each creature of the instance, the player first, [these](#a-creature-in-a-dump) |

#### A creature in a dump

| Field | Meaning |
| --- | --- |
| `name` | Its name |
| `position`, `velocity` | In blocks, and in blocks per second |
| `push` | What its [pushes](combat.md#push) add to the `velocity`, in blocks per second, positive to the right. Left out at 0 |
| `is_grounded` | Whether it stands on something |
| `hp`, `stamina` | How much it has left of each |
| `is_refused` | That it was asked for a [move](combat.md#moves) in this tick, and had no [stamina](combat.md#stamina) for it. Left out unless it was |
| `balance` | Its [state of balance](combat.md#the-states): `Perturbed`, or `Stumbling(left: 33)`, `Falling(left: 16)` or `GettingUp(left: 16)`, with the ticks that it lasts at least. For `Falling` those are the ticks that the body still has to [lie](combat.md#getting-up), and 0 is one that has no room to get up. The points of the body aren't in the dump, but `velocity` is theirs and the digest covers them. Left out while it is `Steady` |
| `ledge` | What it does on [a ledge](movement.md#a-ledge): `Hanging`, or `Climbing(left: 12)`, with the ticks that the climb still takes. Left out without one |
| `facing` | `Left` or `Right`. A [move](combat.md#moves) locks it |
| `turn` | The tick of [the turn](kinematics.md#the-turn) that its body is in, from 1. Left out without one, and so in the tick that ends it |
| `weapon` | The key of the item in its front hand. Left out with an empty hand |
| `move` | The move it is in: its `key`, its `tick` from 1, and its `phase`, `Startup`, `Active` or `Recovery`. Once its strike has [hit](combat.md#hits), also its `hits`, such as `(creature: 1, part: Head, tick: 33)`: which of the dump's `creatures`, from 0, which [part](kinematics.md#drawing) of it, and in which tick of the move. Once its strike was [parried](combat.md#parries), `is_parried: true`. Once a strike has met its parry, `met`, such as `(creature: 1, tick: 7, result: Parried)`: whose strike it was, in which tick of the parry, and that it was parried or which rule failed, `NotWorking`, `FacesAway` or `LineNotCovered`. All of these stay as long as the move does. A stumble or a fall ends it with its tick, so look at every tick for what came before one. `move` is there from the tick that got the press to the move's last, and left out without one |

### Formats

State dumps, scripts, replays and the actions of a click are RON. Each line of dumps is a whole RON value, and so is the line of actions. `--list-screens` and `--check` print plain text.

### The digest

`Instance::digest` is a 64-bit hash of the state. It covers all of every creature, limbs and the points of a [fallen](combat.md#falls) body included, the player's inventory, and each scene's `scene_id`, starts, size and tiles. It leaves out names and descriptions, and the tick, which a dump prints beside it.

Two runs that end in the same state have the same digest, on the same source, toolchain and system. It isn't for comparing across systems, whose `sin` and `acos` can differ in the last digit, or across a change to a state type, whose field names are part of what is hashed.

### The frame

`--out PATH` saves what a player would see at the last tick, the prompt, [the hotbar](menus.md#the-hotbar-in-play) and [the bars](menus.md#the-bars-in-play) included, as a PNG. `draw_frame` draws it by the same code as the player's frames ([main-loop](main-loop.md#interfaces)). With `--every N` there is still one picture, of the last tick.

- **The picture is the canvas:** 1920x1080 whatever the display is, with the canvas's own numbers and no colour profile. A wide-gamut screen on macOS shows the game's window more vivid ([rendering](rendering.md#the-window)).
- **It is of the tick itself.** The window draws between two ticks, up to one tick behind.
- **The view** follows the player, as in play. `--camera X,Y` centres it on another point, in blocks, and it stays on the map ([rendering](rendering.md#the-camera)). That is the middle of the view, while a dump's `position` is a hitbox's top-left corner. The view is 60 blocks wide and 33.75 high.
- **`--overlay`** draws the [debug overlay](debug-tools.md#the-overlay) in it: each creature's hitbox, the solid tiles near it, its velocity, its push and its numbers. The dump is the same.
- **The path** is relative to the current folder. Its folders are made, a file that is there is replaced, and the file is a PNG whatever its name ends in.

No window opens and no display is needed. It does need a graphics driver, which on a machine with no GPU, such as a CI runner, can be a software one. The graphics device opens before the simulation runs, so with no driver nothing is printed on stdout. Without `--out` no graphics device opens.

The same command gives the same picture on the same machine. Another GPU can differ at the edges of a turned limb, so compare two pictures from one machine, never with a saved one.

### A menu screen

`--screen KEY` draws a [screen](menus.md) and saves it at `--out`, in place of a run: no tick runs, and no state is dumped. stdout is empty, except for what [a click](#a-click) did. The picture is of the canvas, as [a frame](#the-frame) is, and needs a graphics driver too. The game's own code draws the screen, so it looks as it would in the window.

- **What it is over.** A screen that uses the inventory ([`needs_instance`](menus.md#screens-today)) is drawn over a new instance, at tick 0, with the prompt of play and without its hotbar and bars. Any other is drawn by itself, opened from the main menu, which is where going back from it leads.
- **The mouse** is at `--mouse X,Y`, in canvas pixels, and at 0,0 without it. What is under it looks hovered, and an item there shows its tooltip. A point off the canvas is an error.
- **`--press`** holds the left button down at `--mouse`, which it needs, so a button there has its pressed look. Nothing is clicked. A slot has no pressed look.
- **`--click`** clicks at `--mouse`, which it needs ([below](#a-click)). It can't go with `--press`: a click lets go of the button, and a press holds it.
- **`--item SLOT=KEY`** puts an item in a slot of the new instance first, over what is there. It can be given more than once. The slots are `armor:head`, `armor:chest`, `armor:legs`, `armor:feet`, `hotbar:0` to `hotbar:8`, `inventory:0` to `inventory:17`, and `mouse`, what the mouse holds. Any item fits any slot ([items](items.md#the-inventory)). On a screen that has no use for the inventory it is an error.
- **It isn't a run,** so it can't go with `--ticks`, `--every`, `--hold`, `--camera`, `--overlay`, `--test-scene` or `--script`. `--record` is for the window only.
- **A screen or an item that isn't in the registry** is a bad command line: the message has the closest ones. A file that didn't parse isn't in the registry, and the warning about it is above that message.
- **A screen that can't be drawn,** such as one whose window skin or background isn't there, is a message and exit code 1. No picture is saved. A `SpriteButton` with no texture is only left out of the picture, as in the game: run `--check assets` too, which finds both.

`--list-screens` prints the key of every screen in the registry, one a line, in alphabetical order. It runs and draws nothing, so it needs no graphics driver, and it goes with no other option but `--headless`.

#### A click

`--click` presses and lets go of the left button at `--mouse`. The menus carry out what that does, the actions are printed, and the picture is of the frame after: the inventory once two slots are exchanged, for example, with the item in the mouse's hand.

```
$ cargo run -q -- --headless --screen soulrend:inventory --mouse 400,870 --click --out swap.png 2>/dev/null
[SwitchItemWithMouse(Hotbar(0))]
```

- **The line** is a RON list of the [`UiAction`s](menus.md#model) that the frame of the click carried out, in order, and `[]` if there were none. A click does at most one thing, so today there is never more than one.
- **If the click leaves the screen,** the picture is of what comes next. The main menu's play button gives the instance manager, and the inventory's Close button gives play with no screen open.
- **An action that can't be carried out**, such as `OpenMenu` with a screen that isn't there or that needs an instance, is a message that names it and exit code 1. No screen of today's has one. Nothing goes to stdout, and no picture is saved.

### Determinism

The same command line gives the same dumps on the same build. With `--data`, the values in the folder count too. This rests on the fixed tick ([main-loop](main-loop.md#the-tick)), fixed seeds, and nothing in `sim` that reads the clock.

### Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The run finished and its output was written, or the check found no problem |
| 1 | The check found a problem. Or the assets, the params file, the scene, a menu screen, the window, the graphics device or a file, such as a script or a recording, failed: the message on stderr names which |
| 2 | Bad command line. What is wrong and the usage go to stderr |
| 101 | A panic, which is a bug in the game. A headless run turns one into code 1 only while it makes the instance or the sprites, or draws a menu screen; one in a tick or while drawing play for `--out` keeps its place in the code and its backtrace |

## Interfaces

- **Reads:** the command line, the embedded assets, a script file, and a params file with `--data`.
- **Writes:** stdout for the result only, stderr for messages, and the PNG. Never a save.

## Tunables

The command line's defaults, in the feature doc's [Config / tunables](../features/headless-render.md#config--tunables).

## Edge cases

- **The start-up registry dump** is long and goes to stdout. A headless run leaves it out, so its output can be parsed.
- **A new instance's player isn't grounded** until its first tick, though it stands on the ground: `is_grounded` is found by a step.
- **A picture that can't be written** is an error, but the dump is on stdout by then, and is right.
- **A headless frame's time isn't a performance figure.** Only a run in the window has one ([the frame log](debug-tools.md#the-frame-log)).

## Deferred

None.

## Rationale

The state dump comes first because it needs no display and answers most questions about rules: did it land, did the wall stop it. A picture is for what only an eye can judge. The mode follows the one in the sibling project *A Tally of Those Who Died*.
