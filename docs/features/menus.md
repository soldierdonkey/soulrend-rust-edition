# menus

Data-driven screens, their widgets and actions, and the instance screens. Behaviour is in the spec: [menus](../spec/menus.md).

## Files

- `game/crates/data/src/ui.rs`: the types a screen's data file parses into, `UiAction` and `SlotBinding`
- `game/crates/data/src/ui/tests.rs`: tests of which screens need an instance
- `game/crates/game/src/menu.rs`: the module list
- `game/crates/game/src/menu/screen.rs`: `render_screen` and carrying out actions
- `game/crates/game/src/menu/widget.rs`: drawing widgets and reading the mouse
- `game/crates/game/src/menu/layout.rs`: where windows and widgets go
- `game/crates/game/src/menu/prompt.rs`: `draw_prompt`, the red lines of the instance screens and of play
- `game/crates/game/src/menu/main_menu.rs`, `game/crates/game/src/menu/instance_manager.rs`, `game/crates/game/src/menu/instance_creator.rs`: the three menu states
- `game/assets/soulrend/gui/`, `game/assets/menu/`: screens and button textures

## How it works

`render_screen` is on `Runtime` because a widget may need the player's inventory, and an action may change the game state.

`draw_state` in `frame.rs` ([main-loop](main-loop.md)) draws the screen in `InGameState::open_screen` over play, and `CloseCurrentMenu` clears that field. `process_ui_action` names every `UiAction`, so a new one doesn't compile until it has an arm.

## Config / tunables

The values are in the file, and only there ([data](data.md#how-it-works)).

| Key | File | Effect |
| --- | --- | --- |
| `prompts.size` | `game/assets/config/params.ron` | The red lines on the instance screens and in play |
| `prompts.x`, `prompts.play_x` | `game/assets/config/params.ron` | Where they start, on the instance screens and in play |
| `prompts.y` | `game/assets/config/params.ron` | The first line's baseline |
| `prompts.line_height` | `game/assets/config/params.ron` | From there to the next |

## Tests

[main-loop](main-loop.md#tests)'s `frame/tests.rs` draws the three menu states with no window. It tests that the main menu's background reaches the corners, where the play button is drawn, its looks under the mouse, its click, and how high the instance manager's prompts are. `each_prompt_and_tooltip_size_changes_a_picture` changes each value of `prompts` and `tooltip`. It tests a screen open over play too: a click on Close closes the inventory and leaves the instance as it was, play goes on under it, and Escape leaves with it open, after a click in the same frame. And it tests that `OpenMenu`, which nothing carries out, is named by the panic. No end-to-end test covers the message a headless run makes of that, since no screen has the action.

`ui/tests.rs` tests which screens work only in play. [headless-render](headless-render.md#tests)'s tests draw both of today's screens through the program, with the mouse on a slot and on a button, and click on them.

No key opens the inventory in the game. To look at a screen, save it with `--screen` ([headless-render](../spec/headless-render.md#a-menu-screen)). By hand, with `cargo run`: the real mouse.

## Changes

- 2026-12-24: the main menu's file is RON ([data](../spec/data.md#from-json-to-ron)). Its pictures are the same to the byte: with the mouse away, on the play button and pressing it, and after clicks on the button and either side of each edge. The window wasn't opened.
- 2026-12-24: the prompts' size and places are in [the params file](../spec/data.md#the-params-file), and `draw_prompt` draws all of them. No pixel changed on the instance manager or in play. The instance creator's screen has the same code, and wasn't compared: no headless run reaches it.
- 2026-12-24: an inventory slot's skin is drawn at the widget's `size`, as its item is and its click works, in place of the constant `ITEM_SIZE`. Every slot in the inventory's file is 120x120, as the constant was, so no pixel changed.
- 2026-12-23: Close in the inventory closes it, where it panicked. `InGameState::open_screen` holds the screen that is open over play, which nothing sets yet but tests and headless runs, so the game looks and behaves as before. Pictures were looked at: play after a click on Close, and the inventory open over a walking player with the debug overlay on. The window wasn't opened.
- 2026-12-23: `UiAction` can be written as RON, for a headless click ([headless-render](headless-render.md)).
- 2026-12-23: added `UiScreenRegistryData::needs_instance`, for a headless run that draws a screen ([headless-render](headless-render.md)).
- 2026-12-23: a click on a slot prints only in a frame of the debug printout, so a headless run's stdout has only its result ([headless-render](headless-render.md)).
- 2026-12-23: a click on a slot goes through `InGameState::swap_with_mouse`, so that a [replay](debug-tools.md#replays) has it. The swap is the same.
- 2026-12-23: the instance creator calls `Instance::new` ([world](world.md)) in place of making the world itself. The instance is the same.
- 2026-12-23: everything here takes the `Canvas` it draws on ([rendering](rendering.md)). The screens look the same.
- 2026-12-22: widgets and windows use `sim`'s `Rect` and `render`'s `Color` in place of macroquad's. Which edges of a widget count as hovered is unchanged.
- 2026-12-22: the mouse and the keys come from `Inputs`, passed in ([main-loop](main-loop.md)), with behaviour unchanged.
- 2026-12-22: buttons and prompts use the game's font ([rendering](rendering.md)). The inventory's Close button went from size 60 to 48.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Layout became functions in `layout.rs`, since the types moved to `data`.
