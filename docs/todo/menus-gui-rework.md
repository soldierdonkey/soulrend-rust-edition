# menus-gui-rework

Rework how screens are laid out, clicked and drawn. `iter_widgets` in `game/crates/game/src/menu/widget.rs` does all of it in one loop, so overlapping widgets both take a click, little can be tested without a graphics device, and each new kind of widget makes it longer.

- **Feature:** `menus` ([doc](../features/menus.md))
- **Added:** 2026-12-24
- **Progress:** 0/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a screen goes through layout, interaction, drawing and actions as separate steps, the first two tested with no graphics device; a click does at most one thing; and every menu is a screen in a data file.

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

- [ ] Save pictures to compare against, from `game/`: both screens with the mouse away, on each kind of widget, with `--press` and with `--click`, and the inventory with `--item mouse=KEY`. Keep what each `--click` prints.
- [ ] Split out layout and interaction, with tests that need no graphics device. Behaviour doesn't change yet: overlapping widgets still both act. The pictures and the printed actions are the same to the byte.
- [ ] Split drawing from applying, and pass the inventory in, so that widgets don't read `Runtime`. The same comparison.
- [ ] Only the topmost widget is hovered and clicked. Test overlaps, the held item, and a widget in a group.
- [ ] A click needs its press on the same widget. Test a drag onto a button, a drag off it, and a press and release in one frame. A button dragged onto doesn't look pressed.
- [ ] Remove `UiAction::Tooltip`: the tooltip is drawn from the hovered slot. `--click` no longer prints it, so change `game/crates/game/tests/headless.rs` and [the click](../spec/headless-render.md#a-click) with it.
- [ ] Improve the data format. Convert the inventory to RON, add a widget for a grid of slots and use it for the armour and the hotbar, and make `Center` on a widget centre it on its parent. The inventory's pictures are the same to the byte.
- [ ] Make the instance manager and creator screens in data files, with a text label widget, and carry out `OpenMenu`. Settle the open questions first.
- [ ] Checked by the owner in the running game.
- [ ] Update the feature doc, the specs ([menus](../spec/menus.md), [main-loop](../spec/main-loop.md), [headless-render](../spec/headless-render.md)), the [feature map](../feature-map.md) and CHANGELOG.md.

## Open questions

They only hold up the instance screens' step. Settle them with `/resolve`.

1. **What do the instance manager and creator look like as screens?** Recommended: the same red text in the same places, with Space and Escape as now, so that the step changes no picture. Buttons and a background can follow in the data files alone. The other choice is to design them now.
2. **How does a screen file say what a key does?** Recommended: an optional list of keys and actions on the screen, such as `keys: [(Escape, OpenMenu("soulrend:main_menu"))]`. Escape and E in play stay in code, since they have [rules of their own](../spec/menus.md#a-screen-over-play).
3. **What does `OpenMenu` do?** Recommended: in play, it replaces `InGameState::open_screen`. Outside play, it replaces the current screen, and one `GameState::Menu` holding a screen's key takes the place of `MainMenu`, `InstanceManager` and `InstanceCreator`. There is no stack of screens to go back through until something needs one.

## To check in the running game

`cargo run` from `game/`:

- [ ] The play button looks right under the mouse and pressed, and works.
- [ ] Pressing elsewhere and letting go on a button does nothing, and so does pressing a button and letting go elsewhere.
- [ ] In the inventory, items are picked up, put down and exchanged, and quick clicks aren't missed.
- [ ] Tooltips show over items, on top of everything, with an item on the mouse too.
- [ ] Close, E and Escape work as before.

## Files

- `game/crates/data/src/ui.rs`, `game/crates/data/src/ui/tests.rs`
- `game/crates/data/src/check.rs`, `game/crates/data/src/check/tests.rs`: `--check assets` walks the widgets, so new kinds go here too
- `game/crates/game/src/menu.rs`, `game/crates/game/src/menu/`
- `game/crates/game/src/tooltip.rs`
- `game/crates/game/src/runtime.rs`, `game/crates/game/src/input_state.rs`, `game/crates/game/src/input_state/tests.rs`
- `game/crates/game/src/state.rs`, `game/crates/game/src/frame.rs`, `game/crates/game/src/frame/tests.rs`
- `game/crates/game/src/headless.rs`, `game/crates/game/tests/headless.rs`
- `game/assets/soulrend/gui/`

## Notes

- 2026-12-24: the owner asked for the rework, and for this write-up of the plan proposed to them. The details of the design are the agent's.
- 2026-12-24: left out until a screen needs them: keyboard and gamepad navigation, animations, and automatic layout. The 18 main slots are left out too, since the inventory will be [revised later](../roadmap.md#later); the grid makes them short to add.
