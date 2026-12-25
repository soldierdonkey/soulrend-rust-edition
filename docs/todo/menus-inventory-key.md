# menus-inventory-key

E opens the inventory in play. The screen works, but no key opens it.

- **Feature:** `menus` ([doc](../features/menus.md))
- **Added:** 2026-12-24
- **Progress:** 0/5 (keep in sync with the row in [../TODO.md](../TODO.md))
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

## Steps

- [ ] E opens the inventory in play, and Escape closes it before it leaves the instance. The prompt says what Escape does.
- [ ] The movement keys, and a jump pressed just before, are ignored while a screen is open. The world keeps running.
- [ ] Settle what E does during `--script`, and test that a recording made with the inventory open plays back to the same digest.
- [ ] Checked by the owner in the running game.
- [ ] Update the feature doc, the specs ([menus](../spec/menus.md#a-screen-over-play), [main-loop](../spec/main-loop.md)), the [feature map](../feature-map.md) and CHANGELOG.md.

## Files

- `game/crates/game/src/frame.rs`, `game/crates/game/src/state.rs`, `game/crates/game/src/runtime.rs`
- `game/crates/game/src/frame/tests.rs`, `game/crates/game/src/input_state/tests.rs`

## Notes

- 2026-12-24: Close in the inventory already closes it, by `CloseCurrentMenu`.
