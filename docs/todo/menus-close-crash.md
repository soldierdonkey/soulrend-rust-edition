# menus-close-crash

Clicking Close in the inventory crashes the game, because `CloseCurrentMenu` isn't handled. Play doesn't reach it today, since nothing opens the inventory, so fix it before anything does.

- **Feature:** `menus` ([doc](../features/menus.md))
- **Added:** 2026-12-23
- **Progress:** 6/6 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a click on Close closes the open screen and leaves the player in the same instance, with no panic, and a test shows it.

## The fault

`Runtime::process_ui_action`, in `game/crates/game/src/menu/screen.rs`, ends in a `_` arm that panics. `CloseCurrentMenu` and `OpenMenu` both reach it. The only button with `CloseCurrentMenu` is Close in `soulrend:inventory`.

Handling the action isn't enough: the game doesn't keep which screen is open, so there is nothing to close. The inventory's `render_screen` call in `draw_state` (`game/crates/game/src/frame.rs`) is commented out, and if it were put back it would draw the inventory in every frame.

To see it with no window, from `game/`. It exits with code 1 and names the action:

```
cargo run -- --headless --screen soulrend:inventory --mouse 1080,660 --click --out target/headless/close.png
```

## Decisions

Proposed on 2026-12-23 when this was written. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| The open screen | `InGameState` holds the key of the screen that is open over play, or none. A new instance has none |
| `CloseCurrentMenu` | Clears it. With no screen open, it does nothing |
| A headless click | Differs from the note of 2026-12-23 below: `draw_screen` opens its screen in the state, so Close has something to clear and the picture is of play. This way a headless picture and play share one path, and the picture is of the frame after the click, as the spec says |
| Escape with a screen open | Inferred: it leaves the instance, as now, after the screen has carried out a click in that frame. The other way round, the inventory would be drawn with no instance, which panics |
| Opening the inventory | Not part of this todo. Which key opens it, and whether play pauses, are the owner's to decide |

## Steps

- [x] Add a test that fails today: with the inventory open over play, a click on Close leaves no screen open, the same instance and no panic.
- [x] Keep the open screen in `InGameState`, and draw it over play in place of the commented-out call.
- [x] Handle `CloseCurrentMenu`.
- [x] Name `OpenMenu` in the `match` in place of `_`, so that the compiler finds the next action nobody handles. It can keep panicking until a screen uses it.
- [x] Change `an_action_that_cant_be_carried_out_is_named`, in `game/crates/game/tests/headless.rs`, which expects this crash: the command above now exits with 0. Save its picture and look at it.
- [x] Update the feature doc, the [menus spec](../spec/menus.md#widgets), and the [headless-render spec](../spec/headless-render.md#a-click) if it names the crash. CHANGELOG.md needs no line while a player can't open the inventory.

## Files

- `game/crates/game/src/menu/screen.rs`, `game/crates/game/src/frame.rs`, `game/crates/game/src/in_game.rs`
- `game/crates/game/src/frame/tests.rs`, `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-23: found by the headless click (`--click`), which was the first thing to press Close.
- 2026-12-23: a headless `--screen` run draws its screen itself, with `draw_screen`, and doesn't open it in the state. So Close has nothing to clear there, and the picture still shows the inventory.
- 2026-12-23: [debug-tools-overlay](debug-tools-overlay.md) is changing `frame.rs` and `in_game.rs`, so do this after it.
- 2026-12-23: the end-to-end test of an action that can't be carried out is gone, since no shipped screen has one. `frame/tests.rs` tests that the panic names `OpenMenu`.
