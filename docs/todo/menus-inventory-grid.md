# menus-inventory-grid

Put the 18 main inventory slots on the inventory screen as a `SlotGrid`. The player already has them (`Inventory::inventory` in `sim`), but the screen shows only the armour and the hotbar, so they can't be used in play.

- **Feature:** `menus` ([doc](../features/menus.md))
- **Added:** 2026-12-25
- **Progress:** 0/4 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `soulrend:inventory` shows all 18 slots, and in the running game an item can be moved between them, the hotbar and the armour.

## Design

One more `SlotGrid` in the screen's file, before the hotbar's. No Rust code changes but tests: `SlotGrid`, `Inventory(n)` bindings, swaps, replays and `--item inventory:N` all work already.

| Field | Value |
| --- | --- |
| `position` | `Coordinates(210, -190)` |
| `size` | `(820, 400)` |
| `slots` | `Inventory(0)` to `Inventory(17)`, in order |
| `columns` | 6, so 3 rows |
| `gap` | 20 |
| `sprite` | `"soulrend:button"` |

The slots are 120x120, as the others are. The grid's top is level with the armour's, and its columns line up with the last six of the hotbar. The window, the armour, the hotbar and Close stay where they are.

## Steps

- [ ] Add the grid to `game/assets/soulrend/gui/inventory/data.ron`. In `game/crates/game/tests/headless.rs`, `a_click_on_nothing_changes_nothing` clicks at 1000,300, which is now a slot: move it to an empty place, such as 1400,660. Add a test that a click on the first main slot (820,210) and on the last (1520,490) each give `SwitchItemWithMouse` with the right `Inventory(n)`.
- [ ] Look at pictures of the screen: empty, with items in `inventory:0` and `inventory:17`, and with the mouse on a slot. Outside the grid, nothing differs from before.
- [ ] Checked by the owner in the running game: items are picked up, put down and exchanged between the main slots, the hotbar and the armour, and are still there after the inventory is closed and opened.
- [ ] Update the feature doc, [the menus spec](../spec/menus.md#screens-today), which says these slots have no widgets, the tooltip's edge case in [the items spec](../spec/items.md#edge-cases), [the roadmap](../roadmap.md) and CHANGELOG.md.

## Files

- `game/assets/soulrend/gui/inventory/data.ron`
- `game/crates/game/tests/headless.rs`
- `docs/features/menus.md`, `docs/spec/menus.md`, `docs/spec/items.md`, `docs/roadmap.md`, `CHANGELOG.md`

## Notes

- 2026-12-25: the owner asked for this todo. The agent proposed the layout. It was tried in a copy of the project: `--check assets` found nothing, the picture looked right, and of all the tests only `a_click_on_nothing_changes_nothing` failed.
- 2026-12-25: two rows of nine, as wide as the hotbar, were considered. They don't fit between the armour and the hotbar, so the window would have to be nearly as tall as the canvas, and Close would have to move.
- 2026-12-25: a tooltip is cut off at the canvas's right edge over the grid's last column, as it already is over the last hotbar slot. Fixing that is left out.
- 2026-12-25: the rest of the revised inventory is left out too, such as which items fit which slots.
- 2026-12-25: the owner settled the layout: 6 columns by 3 rows, as in [Design](#design). Nothing is left to ask.
