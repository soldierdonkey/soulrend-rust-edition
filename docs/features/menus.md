# menus

Data-driven screens, their widgets and actions, and the instance screens. Behaviour is in the spec: [menus](../spec/menus.md).

## Files

- `crates/data/src/ui.rs`: the types a screen's JSON parses into, `UiAction` and `SlotBinding`
- `crates/game/src/menu.rs`: the module list
- `crates/game/src/menu/screen.rs`: `render_screen` and carrying out actions
- `crates/game/src/menu/widget.rs`: drawing widgets and reading the mouse
- `crates/game/src/menu/layout.rs`: where windows and widgets go
- `crates/game/src/menu/main_menu.rs`, `crates/game/src/menu/instance_manager.rs`, `crates/game/src/menu/instance_creator.rs`: the three menu states
- `assets/soulrend/gui/`, `assets/menu/`: screens and button textures

## How it works

`render_screen` is on `Runtime` because a widget may need the player's inventory, and an action may change the game state.

## Config / tunables

None.

## Tests

None. By hand: `cargo run`.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged. Layout became functions in `layout.rs`, since the types moved to `data`.

## Gotchas

None yet.
