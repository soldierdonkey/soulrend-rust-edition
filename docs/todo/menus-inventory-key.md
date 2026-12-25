# menus-inventory-key

E opens the inventory in play. The screen worked, but no key opened it.

- **Feature:** `menus` ([doc](../features/menus.md))
- **Added:** 2026-12-24
- **Progress:** 4/5 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in play, E opens the inventory, the world keeps running under it while the player ignores the movement keys, and Escape closes it without leaving the instance.

## Decisions

From the owner on 2026-12-24, except where a row says otherwise. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| The key | E opens the inventory |
| The world under it | It keeps running |
| The movement keys under it | Ignored. The player still falls and slows down |
| Escape | Closes the open screen first. With none open, it leaves the instance, as before |
| The 18 main slots | Not added. The owner will revise the inventory later |
| E while it is open | Inferred: closes it. No precedent |
| A movement key still held when it closes | Inferred: counts again at once (mirrors how the held keys are read each frame) |
| Which tick is the first ignored | Inferred: the first of the frame of the press, so nothing pressed with E counts (mirrors `read_inputs` before `advance` in `game/crates/game/src/frame.rs`) |
| E during `--script` | Inferred: it works, and the script goes on (mirrors Comma and Escape, `docs/spec/debug-tools.md#playing-one`) |
| The prompt while it is open | Inferred: "Press Escape to close the menu!" (mirrors `game/crates/game/src/menu/instance_manager.rs`) |

## Steps

- [x] E opens the inventory in play, and Escape closes it before it leaves the instance. The prompt says what Escape does.
- [x] The movement keys, and a jump pressed just before, are ignored while a screen is open. The world keeps running.
- [x] Settle what E does during `--script`, and test that a recording made with the inventory open plays back to the same digest.
- [ ] Checked by the owner in the running game.
- [x] Update the feature doc, the specs ([menus](../spec/menus.md#a-screen-over-play), [main-loop](../spec/main-loop.md)), the [feature map](../feature-map.md) and CHANGELOG.md.

## To check in the running game

`cargo run` from `game/`, then into an instance:

- [ ] E opens the inventory, and E closes it. Holding E doesn't make it flicker.
- [ ] While running or in a jump, E: the player slows down, falls and lands, and W, A, D do nothing. The window covers the player, so watch the ground at its sides, or close it again.
- [ ] With D still held, closing the inventory makes the player walk again.
- [ ] Escape closes the inventory, and a second press leaves the instance. The red line at the top says which.
- [ ] A click takes the axe from the head slot. It is still on the mouse after closing and opening again.

## Files

- `game/crates/game/src/frame.rs`, `game/crates/game/src/state.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/in_game.rs`
- `game/crates/game/src/frame/tests.rs`, `game/crates/game/src/input_state/tests.rs`, `game/crates/game/src/in_game/tests.rs`, `game/crates/game/src/runtime/tests.rs`

## Notes

- 2026-12-24: Close in the inventory already closes it, by `CloseCurrentMenu`.
- 2026-12-24: built. The ticks get an empty `Actions` while a screen is open, before they are recorded, so replays needed no change. E is read before the ticks, and Escape after the screen's click. The window is opaque and in the middle, so it covers the player: that the player slows down and lands shows in the ground moving at its sides, and once it closes. Only the owner's look is left.
