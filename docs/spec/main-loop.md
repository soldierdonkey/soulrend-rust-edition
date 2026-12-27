# main-loop

## Summary

The main loop reads input, updates and draws the current game state on the canvas, and scales the canvas to the window. The game state says which screen is showing.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).
- The Window and input row in [decisions](../decisions.md#decisions).
- The Tick row in [decisions](../decisions.md#decisions).

## Model

- **`Runtime`** (`game`): `current_state: GameState`; `overlay`, whether play is drawn with the [debug overlay](debug-tools.md#the-overlay); and two for [`--record`](debug-tools.md#recording-one): `recording`, true if instances are recorded, and `finished`, the replay of one that has ended, until it is saved.
- **`GameState`** (`game`): `Menu`, with the [stack of screens](menus.md#the-stack) that are open, or `InGame(InGameState)`.
- **`InGameState`** (`game`): `instance: Instance`, the simulation's whole state ([world](world.md#model)); `actions: Actions`, what the next tick is given; `clock: TickClock`; and three that are only for drawing: `previous: Vec<Creature>`, every creature one tick ago, `camera`, a point to look at in place of the player, which only a headless run sets, and `refused`, how many ticks ago the player had no stamina for a press ([the bars](menus.md#the-bars-in-play)). `open_screens` are the keys of the [screens open over play](menus.md#a-screen-over-play). `tape: Tape` says whether the ticks are given the keyboard's `Actions` or a [script](debug-tools.md#replays)'s, and whether they are recorded.
- **`TickClock`** (`game`): the time since the last tick, from which each frame's ticks are counted.
- **`Inputs`** (`game`): one frame's keyboard and mouse. `mouse_position` is in canvas pixels, `mouse_down` is set while the left button is held, and `mouse_released` if it was let go since the last frame. Each is where that press began, in canvas pixels. `mouse_pressed` and `right_pressed` say that the left or the right button went down since the last frame, even if it is up again by now. `keys_down` and `keys_pressed` are the `Key`s held and just pressed.
- **`Key`** (`data`): a key the game uses, named by its place on a US keyboard.
- **`InputState`** (`game`): the keyboard and mouse between frames, from which each frame's `Inputs` is made.

## Behaviour

### Start

The command line is parsed first. The window opens if it has no options, or only `--overlay`, `--seconds` or `--no-vsync`, or with `--test-scene NAME` or `--script PATH`, which start the game in play with no menu first, in a [test scene](debug-tools.md#test-scenes) or as a [replay](debug-tools.md#playing-one) says. `--record PATH` can go with no other option or with `--test-scene`, and changes nothing that is seen. `--overlay` and [`--seconds N` and `--no-vsync`](debug-tools.md#the-frame-log) can go with any of these. The other options are in [headless-render](headless-render.md). From there the order matters. `data::assets::init` parses the assets and returns the ones that failed, which are printed to stderr. Then the window opens fullscreen, without changing the display's resolution, and the graphics device with it. `render::sprites::init` makes the textures, which needs the device. The registries' contents are then printed to stdout.

If the window or the graphics device can't be opened, the game prints why on stderr and exits with code 1.

### The frame

1. Turn what the keyboard and mouse did since the last frame into an `Inputs`, once, and set the debug flag if Period was pressed. The rest of the frame is handed that `Inputs`.
2. Run the current state, which updates and draws on the canvas. A menu does both in one call. In play, Comma turns the [debug overlay](debug-tools.md#the-overlay) on or off first.
3. Draw the canvas to the window, scaled to fit and centred, with black bars, and wait for the display to take it (vsync), unless `--no-vsync` was given.

The frame time is from the start of the last frame to the start of this one. The first frame counts as a 60th of a second. While the window is hidden, step 3 is left out and the game goes on: a timer starts a frame a 60th of a second after the last one ended.

In game, step 2 is three calls on `InGameState`. `read_inputs` opens the inventory or closes a screen if E was pressed, and turns the `Inputs` into `Actions`, unless a script plays. With a [screen open](menus.md#a-screen-over-play) the `Actions` ask for nothing. `advance` runs the [ticks](#the-tick) that are due, and needs no graphics device. `draw` draws the scene centred on the player, or on `camera` if it is set, then the creatures in the player's world and scene, then the debug overlay if it is on, and changes nothing. The player is drawn last, so it is over every other creature. The prompt, and [the hotbar](menus.md#the-hotbar-in-play) or the [open screen](menus.md#a-screen-over-play), are drawn over that, and Escape is carried out last: it closes the top screen, or leaves the instance if there was none.

### Game states

```mermaid
stateDiagram-v2
    [*] --> MainMenu
    [*] --> InGame: --test-scene or --script
    state Menu {
        MainMenu --> InstanceManager: play button
        InstanceManager --> InstanceCreator: Space or New instance
        InstanceManager --> MainMenu: Escape or Back
        InstanceCreator --> InstanceManager: Escape or Back
    }
    InstanceCreator --> InGame: Space or Create
    InGame --> InstanceManager: Escape, with no screen open
```

What is inside `Menu` are screens, not states: which leads where is in their files ([menus](menus.md#the-stack)).

At the end of a script, or of `--seconds`, the game closes.

Leaving `InGame` drops the instance: nothing is saved but a recording, with `--record`.

### The tick

`sim::step(instance, actions, params)` is one tick: it moves an `Instance` on by `TICK_TIME`, a 60th of a second. The `Actions` are the player's, and [every creature](combat.md#a-tick) is moved, the player first. It reads no clock and nothing random, so the same instance, `Actions` and [params](data.md#the-params-file) always give the same result. The `Actions` it was given stay in the player's `Creature::actions`, and `Instance::tick` counts the ticks.

**Which frame runs it.** `TickClock` adds up the frame times, and each frame runs the ticks that are due: none, one or several. So the simulation goes at one speed whatever the frame rate, and the same `Actions` at each tick give the same positions. A frame runs at most `MAX_TICKS`, and the time past those is dropped: after a stall, play goes on from where it was. Menus run no ticks, and a new instance starts with no time owed.

**Keys.** A tick is given the keys held at the last frame before it. A press that counts once waits for the next tick, and only that tick gets it (`Actions::clear_presses`): R is `dash`, W is `jump`, the left mouse button is `strike`, the right one is `parry` ([combat](combat.md#moves)), and 1 to 9, in the row above the letters, are `pick`, [a hotbar slot](items.md#the-weapon-in-hand). So a tap on W that starts and ends between two ticks still jumps, even with S held by then. W is also a held key, `Direction::Up`, which every tick gets while it is down. S is `Direction::Down`, unless W is held too. Left Shift is held as well, and is `grab`. A press in a menu never reaches a new instance, and one under a [screen open over play](menus.md#a-screen-over-play) never reaches a tick.

**Drawing** goes between the last two ticks, by the time since the last one, so motion is smooth at any frame rate. Each creature is drawn from a `Creature::between` ([kinematics](kinematics.md#between-two-ticks)), and the view follows the player's. The picture is up to one tick behind the simulation.

What a screen changes in the inventory happens between ticks, since screens act while they are drawn.

### Window and input

The window, the keyboard and the mouse come from winit. It reports key and button events, so `game` keeps which are held and which were just pressed (`InputState`). A press and release between two frames count in the next one. A held key's repeats don't count as presses. Keys go by their place on the keyboard, whatever the layout.

The window is drawn at the display's physical pixels, so the picture is sharp on a high-density display. Its colours are in [rendering](rendering.md#the-window).

When the window loses focus, every key and the mouse button are let go, and that isn't a click. On macOS, a click on the window while another app is in front only brings the window forward: the game doesn't get it. The close button ends the game, and so does Cmd+Q on macOS. Either ends a recording, which is saved, and prints the [frame times](debug-tools.md#the-frame-log).

## Interfaces

- **Reads:** the keyboard and mouse, through winit's events, in `game/crates/game/src/app.rs` only.
- **`new_painter`**, once in a run, from a `Gpu` opened with or without a window. Then **`draw_frame`**, on a canvas from `new_canvas`: one frame of any state, with no window. It returns the actions that the [screen](menus.md) on top carried out, for a headless click, and how long its parts took (`Parts`), for the [frame log](debug-tools.md#the-frame-log).
- **Calls:** `sim::step`, in `InGameState::advance` in play (through `Playback::step` for a script), and `render` to draw.
- **Writes:** `data::debug::set_debug_frame`, once per frame.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `TICK_TIME` | `game/crates/sim/src/step.rs` | How long one tick is | s |
| `MAX_TICKS` | `game/crates/game/src/tick_clock.rs` | The most ticks in one frame | ticks |
| `LOGICAL_WIDTH`, `LOGICAL_HEIGHT` | `game/crates/data/src/consts.rs` | The canvas size | canvas pixels |

## Edge cases

- **A long frame** runs several ticks, each a 60th of a second long, so a stall doesn't carry the player through a tile. Below 10 frames a second there are more ticks due than `MAX_TICKS`, and play is slower than real time.
- **The mouse over a black bar** has a position outside the canvas. It isn't clamped, so a widget at the edge doesn't light up.
- **A window with no size**, such as a minimised one on Windows, counts as hidden. The mouse keeps its place on the canvas.

## Deferred

None.

## Rationale

None.
