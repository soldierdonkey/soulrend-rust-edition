# menus-gui-rework

Rework how screens are laid out, clicked and drawn. `iter_widgets` in `game/crates/game/src/menu/widget.rs` does all of it in one loop, so overlapping widgets both take a click, little can be tested without a graphics device, and each new kind of widget makes it longer.

- **Feature:** `menus` ([doc](../features/menus.md))
- **Added:** 2026-12-24
- **Progress:** 11/13 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a screen goes through layout, interaction, drawing and actions as separate steps, the first two tested with no graphics device; a click does at most one thing; and every menu is a screen in a data file.

## Decisions

Settled from 2026-12-24 to 2026-12-25. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| `OpenMenu` | Menus are a stack of screens. `OpenMenu` puts a screen on top, and `CloseCurrentMenu` takes the top one off, which goes back to the one below. It works the same in play and outside it |
| The menu states | One `GameState::Menu` holding a stack of screen keys takes the place of `MainMenu`, `InstanceManager` and `InstanceCreator`. In play, `InGameState::open_screen` becomes a stack too, empty when no screen is open |
| Going back from the instance screens | What Escape does on any screen, the same as `CloseCurrentMenu`: from the creator to the manager, and from there to the main menu, as Escape does now |
| Keys on a screen | Escape goes back on every screen, in code, and does nothing on the main menu, as now. A screen's file can have a list of other keys and their actions, such as `keys: [(Space, OpenMenu("soulrend:instance_creator"))]`. Escape and E aren't allowed in it |
| The look of the instance screens | The rework changes no picture: the same red text in the same places, and the same keys. Once the rework is checked, and before this todo closes, both get plain buttons in the `soulrend:button` skin as well |
| Escape in play | Closes the top screen only. With none open it leaves the instance, as now |
| E in play | With none open, opens the inventory. With any open, closes the top one only |
| What is drawn | Only the top screen of the stack. In play, the world is behind it |
| After leaving an instance | The stack is the main menu, then the instance manager on top. So Escape there goes to the main menu, as now |
| Actions | `StartInstance` is added, for Space in the creator. `EnterInstanceManager` is removed: the play button does `OpenMenu("soulrend:instance_manager")` |
| The red text's size and place | In the screen's file, on each label, as `font_size` is on a `TextButton`. The line in play keeps `prompts` in the params file |
| The grid of slots | It lists its slots: `SlotGrid(slots: [Armor(Head), Armor(Chest), …], columns: 1, gap: 20, …)` |
| Dragging off a button and back | It looks pressed again, and letting go there is a click |
| The instance screens' buttons | A column in the middle of the canvas. Manager: "New instance" above "Back". Creator: "Create" above "Back" |

## What stays

Screens as data files, `UiAction` as a closed list of actions, our own 2D layer, and headless pictures of screens. No GUI library: the 2D drawing and Canvas rows in [decisions](../decisions.md#decisions) already rule on what draws, and on what.

## Design

A frame of a screen is four steps, in this order:

| Step | Takes | Gives |
| --- | --- | --- |
| Layout | The screen's data, the mouse's position (for `Centering::Mouse`) | A flat list of widgets in drawing order, each with its final `Rect` |
| Interact | That list, `Inputs` | The hovered widget, whether it is pressed, and at most one `UiAction` |
| Draw | The list, the interaction, the inventory to read (none outside play) | The picture. The hovered slot's tooltip is last, on top |
| Apply | The action | Changes to `Runtime`. It needs no `Canvas` |

- **The hovered widget** is the topmost under the mouse, so the last in the list. A disabled slot is skipped: the item that the mouse holds is itself a widget under the mouse, and would otherwise take every click. Groups are skipped too.
- **A click** is a press and a release on the same widget. `InputState` keeps where the press began, in window pixels, and `Inputs` gives it in canvas pixels. So a press and release within one frame still works, and the screen has nothing to remember between frames.
- **Skins and window backgrounds** are each picked and drawn by one function, in place of the copies in `widget.rs` and `screen.rs`.

## Steps

Each is its own commit, with its docs.

- [x] Save pictures to compare against, from `game/`: both screens with the mouse away, on each kind of widget, with `--press` and with `--click`, and the inventory with `--item mouse=KEY`. Keep what each `--click` prints. A click on the play button gives the instance manager. No headless run reaches the creator, so save it from a test.
- [x] Split out layout and interaction, with tests that need no graphics device. Behaviour doesn't change yet: overlapping widgets still both act. The pictures and the printed actions are the same to the byte.
- [x] Split drawing from applying, and pass the inventory in, so that widgets don't read `Runtime`. The same comparison.
- [x] Only the topmost widget is hovered and clicked. Test overlaps, the held item, and a widget in a group.
- [x] A click needs its press on the same widget. Test a drag onto a button, a drag off it, a drag off and back, and a press and release in one frame. A button dragged onto doesn't look pressed.
- [x] Remove `UiAction::Tooltip`: the tooltip is drawn from the hovered slot. `--click` no longer prints it, so change `game/crates/game/tests/headless.rs` and [the click](../spec/headless-render.md#a-click) with it.
- [x] Improve the data format. Convert the inventory to RON, add `SlotGrid` and use it for the armour and the hotbar, and make `Center` on a widget centre it on its parent. The inventory's pictures are the same to the byte.
- [x] Write the instance manager and creator as screen files, with a text label widget, `keys` and `StartInstance`. Nothing opens them yet but `--screen`, whose pictures are the same to the byte as those of the states. `data` can't use winit, so it gets the names of the keys, and `Key::from_code` stays in `game`. `--check assets` finds Escape or E in a list.
- [x] Make menus a stack: `GameState::Menu`, a stack over play, `OpenMenu` and `CloseCurrentMenu` on both, and `keys` carried out. Remove the three old states, `EnterInstanceManager`, and what only they use of `prompts`: `x` and `line_height`. The play button uses `OpenMenu`, so what its `--click` prints changes, with the tests in `game/crates/game/tests/headless.rs`. Test going back, in play and outside it, and that a screen that needs an instance gives a clear error outside play.
- [x] The rework is checked by the owner in the running game.
- [x] Only then, add buttons to the instance manager and creator, in their data files alone. The text and the keys stay. Look at the pictures.
- [ ] The buttons are checked by the owner in the running game.
- [ ] Update the feature doc, the specs ([menus](../spec/menus.md), [main-loop](../spec/main-loop.md), [headless-render](../spec/headless-render.md)), the [feature map](../feature-map.md) and CHANGELOG.md. Add the stack of menus to [decisions](../decisions.md#decisions), linked to the menus spec.

## To check in the running game

`cargo run` from `game/`:

- [x] The play button looks right under the mouse and pressed, and works.
- [x] Pressing elsewhere and letting go on a button does nothing, and so does pressing a button and letting go elsewhere.
- [x] In the inventory, items are picked up, put down and exchanged, and quick clicks aren't missed.
- [x] Tooltips show over items, on top of everything, with an item on the mouse too.
- [x] Close, E and Escape work as before.
- [x] Space and Escape go through the instance manager and creator as before.
- [ ] Once they have buttons: each does what its key does.

## Files

- `game/crates/data/src/ui.rs`, `game/crates/data/src/ui/tests.rs`
- `game/crates/data/src/check.rs`, `game/crates/data/src/check/tests.rs`: `--check assets` walks the widgets, so new kinds go here too
- `game/crates/game/src/menu.rs`, `game/crates/game/src/menu/`
- `game/crates/game/src/tooltip.rs`
- `game/crates/game/src/runtime.rs`, `game/crates/game/src/input_state.rs`, `game/crates/game/src/input_state/tests.rs`
- `game/crates/game/src/state.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/in_game/tests.rs`, `game/crates/game/src/runtime/tests.rs`, `game/crates/game/src/frame.rs`, `game/crates/game/src/frame/tests.rs`
- `game/crates/game/src/headless.rs`, `game/crates/game/tests/headless.rs`
- `game/crates/data/src/params.rs`, `game/crates/data/src/params/tests.rs`, `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`
- `game/assets/soulrend/gui/`

## Notes

- 2026-12-24: the owner asked for the rework, and for this write-up of the plan proposed to them. The details of the design are the agent's.
- 2026-12-24: left out until a screen needs them: keyboard and gamepad navigation, animations, and automatic layout. The 18 main slots are left out too, since the inventory will be [revised later](../roadmap.md#later); the grid makes them short to add.
- 2026-12-24: `OpenMenu`. Considered replacing the current screen, a stack of screens, and one state per menu as now. The owner chose the stack: going back always works, so one screen, such as settings, can be reached from both the main menu and play.
- 2026-12-25: the look of the instance screens. Considered keeping them as they are, adding plain buttons, and a full design with new art. The owner chose the first for the rework, so that any changed pixel is a fault, and then the second at the end of this todo.
- 2026-12-25: keys on a screen. Considered a list on the screen with Escape in code, a key on each button, and every key in the file. The first won: Escape can't be forgotten or go back twice in play, and Space works before the instance screens have buttons.
- 2026-12-25: steps 1 to 9 are done, and the owner's check of the rework is next. Two things follow from "one press does one thing": Space and Escape in one frame on an instance screen do only what Space does, where Escape used to win, and a `StartInstance` over play ends the recording of the instance it leaves. The row in decisions is already added.
- 2026-12-25: the owner checked the rework in the running game, and all of it works. The buttons are added, and their check is next.
