# menus

Data-driven screens, their widgets and actions, and the stack that they open on. Behaviour is in the spec: [menus](../spec/menus.md).

## Files

- `game/crates/data/src/ui.rs`: the types a screen's data file parses into, `UiAction` and `SlotBinding`
- `game/crates/data/src/ui/tests.rs`: tests of which screens need an instance
- `game/crates/game/src/menu.rs`: the module list
- `game/crates/game/src/menu/screen.rs`: `update_screen`, a frame of the screen on top, and carrying out actions
- `game/crates/game/src/menu/layout.rs`, `game/crates/game/src/menu/layout/tests.rs`: `layout`, where everything on a screen goes, and its tests
- `game/crates/game/src/menu/interact.rs`, `game/crates/game/src/menu/interact/tests.rs`: `interact`, what the mouse is on and what a click does, and its tests
- `game/crates/game/src/menu/widget.rs`: drawing what is on a screen
- `game/crates/game/src/menu/prompt.rs`: `draw_prompt`, the red line of play
- `game/crates/game/src/menu/hotbar.rs`, `game/crates/game/src/menu/hotbar/tests.rs`: `draw_hotbar`, the hotbar of play, and its tests
- `game/crates/game/src/menu/bars.rs`, `game/crates/game/src/menu/bars/tests.rs`: `draw_bars`, the player's `hp` and stamina in play, and its tests
- `game/assets/soulrend/window/picked/`: the mark of the picked hotbar slot, a three-patch (the folder belongs to [rendering](rendering.md))
- `game/assets/soulrend/gui/`, `game/assets/menu/`: screens and button textures

## How it works

A frame of a screen starts with two steps that need no graphics device. `layout` flattens the screen's data into a list of `Placed`, in drawing order, each with its final `Rect`. `interact` finds the hovered widget in that list, and the actions. Where a press began is in `Inputs`, so a screen has nothing to remember between frames. `draw_widgets` draws the list, with the inventory passed in for the slots, and the tooltip last. `Runtime::process_ui_action` carries out an action, and needs no `Canvas`. It names every `UiAction`, so a new one doesn't compile until it has an arm.

`Runtime::draw_screen` is the first three steps, and `Runtime::update_screen` calls it for the screen on top, then carries out the click, the keys and Escape. It compares `place`, whether the game is in play and how many screens are open, to know whether one of them has left the screen: an action that leaves a screen has to change one of the two.

The stack is in `GameState::Menu` outside play, and in `InGameState::open_screens` in play ([main-loop](main-loop.md)). `Runtime::screens` gives whichever there is, so `open_screen`, `close_screen` and `escape` are the same code for both. `InGameState::read_inputs`, in `in_game.rs`, changes it for E, and gives the ticks an empty `Actions` while a screen is open. That is before a tick is recorded, so a [replay](debug-tools.md#replays) needs to know nothing of screens. `draw_state` in `frame.rs` picks the prompt, and calls `draw_hotbar` if no screen is open. That lays out the file `soulrend:hotbar` and draws it with `draw_widgets`, as a screen, with an `Interaction` in which nothing is hovered.

A new screen is a data file, and an `OpenMenu` in another one that opens it. The code names only the main menu, the instance manager, the inventory and play's hotbar.

## Config / tunables

The values are in the file, and only there ([data](data.md#how-it-works)).

| Key | File | Effect |
| --- | --- | --- |
| `prompts.size` | `game/assets/config/params.ron` | The red line in play |
| `prompts.play_x` | `game/assets/config/params.ron` | Where it starts |
| `prompts.y` | `game/assets/config/params.ron` | Its baseline |
| `bars.x`, `bars.y`, `bars.width`, `bars.height`, `bars.gap` | `game/assets/config/params.ron` | Where the bars of play are, and how large |
| `bars.flash` | `game/assets/config/params.ron` | How many ticks the stamina's lights up at a press that finds none left |

## Tests

[main-loop](main-loop.md#tests)'s `frame/tests.rs` draws the three menus outside play with no window. It tests that the main menu's background reaches the corners, where the play button is drawn, its looks under the mouse, its click, how high the instance manager's text is, that each button of the instance screens does what its key does, that the screens below the top one aren't drawn or clicked, and that a click on Close and Escape in one frame close one screen, and that a click on Close is never a strike in play. `each_prompt_and_tooltip_size_changes_a_picture` changes each value of `prompts` and `tooltip`. It tests a screen open over play too: E shows and hides the inventory, with another prompt while it is open; a click on Close closes it and leaves the instance as it was; Escape closes it before it leaves, alone and in the frame of a click, in play and in a script; and Comma works under it. `the_inventory_marks_the_picked_slot` reads the borders of two hotbar slots, and `play_shows_the_hotbar_and_marks_the_picked_slot` those of all nine in play, with a click on one and with the inventory open.

With no graphics device, `hotbar/tests.rs` tests which slots play's hotbar has, and where. `bars/tests.rs` tests where the bars are, how full, and how a flash fades, `in_game/tests.rs` that a refused press is remembered, and `play_shows_how_much_hp_and_stamina_is_left` in `frame/tests.rs`, which draws, their pixels, and that they aren't under a screen.

With no graphics device, `in_game/tests.rs` tests that E toggles once for each press, that each key for the player is ignored from the first tick of E's frame, that a waiting press is dropped, that a mouse button pressed under a screen, or in E's frame, isn't the player's, that a held key counts again, that the player falls and stops, that a script ends the same with E pressed in it, and that a recording made with the inventory open, slot swaps included, plays back to the same digest. It tests that E closes only the screen on top too. `runtime/tests.rs` tests the stack: going back by Escape and by Close, in play and outside it, a screen that needs an instance and one that isn't there, and that `StartInstance` in play ends a recording.

With no graphics device, `layout/tests.rs` tests where windows, groups and widgets go and in what order, and that every slot of a grid has its skin and its mark, and `interact/tests.rs` what is hovered and clicked: overlapping widgets, the held item, a widget in a group, and presses that are dragged included.

`ui/tests.rs` tests which screens work only in play. [headless-render](headless-render.md#tests)'s tests draw the main menu and the inventory through the program, with the mouse on a slot and on a button, and click on them.

To look at a screen without the game, save it with `--screen` ([headless-render](../spec/headless-render.md#a-menu-screen)). By hand, with `cargo run`: the real mouse, and E.

## Changes

- 2026-12-27: play shows the player's `hp` and stamina in two bars at the bottom left ([combat](combat.md#changes)). Looked at in headless pictures: full, partly empty and flashing. Not checked in the running game.
- 2026-12-25: the mouse buttons, which strike and parry in play, are the screen's while one is open, and in the frame in which E closes it ([main-loop](main-loop.md#changes)). Nothing on a screen works differently.
- 2026-12-25: play shows the hotbar, by a screen's file and the slot widget. Headless pictures were looked at: play with each of two slots picked, a duck, the overlay by a wall, and the inventory. Pictures of play differ from before only in the slots, and those of the menus and the inventory, and the runs, are the same to the byte. Not checked in the running game.
- 2026-12-25: the inventory marks the picked hotbar slot with a white frame, by the new `picked` of a `SlotGrid`. Looked at in a headless picture. The rest of the inventory, 21 other pictures and 20 runs are the same to the byte. Not checked in the running game.
- 2026-12-25: the keys 1 to 9 are ignored under a screen too ([items](items.md#changes)).
- 2026-12-25: the inventory grid (`menus-inventory-grid`) is finished. The owner checked it in the running game.
- 2026-12-25: the inventory screen has the 18 inventory slots, as a `SlotGrid` of 6 columns in its data file alone. Pictures were looked at: empty, with items in the first and last slot, and with a tooltip. Outside the grid they are the same as before. The window wasn't opened.
- 2026-12-25: the GUI rework (`menus-gui-rework`) is finished. The owner checked the instance screens' buttons in the running game too.
- 2026-12-25: the instance manager has the buttons "New instance" and "Back", and the creator "Create" and "Back", in their data files alone. The text and the keys are as they were. Before that, the owner checked the rework in the running game: buttons, drags, the inventory, tooltips and keys.
- 2026-12-25: menus are a stack of screens, in play and outside it. `GameState::Menu` takes the place of the three menu states, `OpenMenu` works, `keys` are carried out, and `EnterInstanceManager` is gone. The instance manager and creator are drawn from their files. The same pictures are the same to the byte, and the play button's click prints `OpenMenu`. Space and Escape in one frame on an instance screen now do only what Space does. The window wasn't opened.
- 2026-12-25: the instance manager and creator are screen files too, `soulrend:instance_manager` and `soulrend:instance_creator`, with the new `Label` widget, `keys` and `StartInstance`. Their pictures are the same to the byte as those of the two states.
- 2026-12-25: the inventory's file is RON, with a `SlotGrid` each for the armour and the hotbar in place of 13 slots written out, and `Center` on a widget centres it on its window or group. The same pictures and printed actions are the same to the byte.
- 2026-12-25: `UiAction::Tooltip` is gone: the tooltip is drawn for the hovered slot, and a click has at most one action. The same pictures are the same to the byte, and a click on an item no longer prints it.
- 2026-12-25: a click needs its press on the same widget, where letting go on one was enough, and a button that a press is dragged onto doesn't look pressed. The same pictures and printed actions are the same to the byte: `--click` and `--press` don't move the mouse.
- 2026-12-25: only the topmost widget is hovered and clicked, where overlapping ones all were. No screen has widgets that overlap but the held item, so the same pictures and printed actions are the same to the byte.
- 2026-12-25: drawing is apart from carrying out actions, and widgets no longer read `Runtime`. The same pictures and printed actions are the same to the byte.
- 2026-12-25: layout and interaction are steps of their own, before drawing. Behaviour is unchanged: 80 pictures of the menus, the inventory and play, and what the clicks print, are the same to the byte.
- 2026-12-24: the inventory key (`menus-inventory-key`) is finished. The owner checked it in the running game: E, Escape, the ignored keys, a key held while it closes, and an item left on the mouse. The 18 main slots were left out on purpose, since the inventory will be revised later.
- 2026-12-24: E opens and closes the inventory in play, the keys for the player are ignored under it, and Escape closes it before it leaves the instance. The prompt says so. Pictures of the inventory before and after differ only in the prompt's words, and those of play, the menus and 74 headless runs are the same. The window wasn't opened.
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
