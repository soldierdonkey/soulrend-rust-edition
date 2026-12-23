# menus

Data-driven screens, their widgets and actions, and the instance screens. Behaviour is in the spec: [menus](../spec/menus.md).

## Files

- `game/crates/data/src/ui.rs`: the types a screen's JSON parses into, `UiAction` and `SlotBinding`
- `game/crates/game/src/menu.rs`: the module list
- `game/crates/game/src/menu/screen.rs`: `render_screen` and carrying out actions
- `game/crates/game/src/menu/widget.rs`: drawing widgets and reading the mouse
- `game/crates/game/src/menu/layout.rs`: where windows and widgets go
- `game/crates/game/src/menu/main_menu.rs`, `game/crates/game/src/menu/instance_manager.rs`, `game/crates/game/src/menu/instance_creator.rs`: the three menu states
- `game/assets/soulrend/gui/`, `game/assets/menu/`: screens and button textures

## How it works

`render_screen` is on `Runtime` because a widget may need the player's inventory, and an action may change the game state.

## Config / tunables

None.

## Tests

None. By hand: `cargo run`.

## Changes

- 2026-12-23: everything here takes the `Canvas` it draws on ([rendering](rendering.md)). The screens look the same.
- 2026-12-22: widgets and windows use `sim`'s `Rect` and `render`'s `Color` in place of macroquad's. Which edges of a widget count as hovered is unchanged.
- 2026-12-22: the mouse and the keys come from `Inputs`, passed in ([main-loop](main-loop.md)), with behaviour unchanged.
- 2026-12-22: buttons and prompts use the game's font ([rendering](rendering.md)). The inventory's Close button went from size 60 to 48.
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Layout became functions in `layout.rs`, since the types moved to `data`.

## Gotchas

None yet.
