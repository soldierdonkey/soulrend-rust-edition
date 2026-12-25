# movement-snap-to-far-side

A body moving slowly beside a tile could snap to the tile's far side, up to 3 blocks away. Play doesn't reach it with today's values, but tuning them could. Both axes are fixed; the owner's look is left.

- **Feature:** `movement` ([doc](../features/movement.md))
- **Added:** 2026-12-23
- **Progress:** 6/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a body that enters a tile's column or row while it overlaps the tile by less than `skin` stays at the face it came from, tests show it from both sides, and the other movement tests pass unchanged.

## The fault

The x move is inset by `skin` (0.02 blocks) at the top and bottom, so a body can move into a tile's column while it overlaps that tile by less than `skin`. The y move has no such inset. It finds the overlap and picks a face by the direction of `velocity.y` alone: rising snaps the body under the tile, and falling snaps it on top. If the body came from the other side, that is the far face. It needs a vertical speed under about 1.2 blocks/s (`skin` in one tick), or one tick carries the body clear of the overlap.

Both were seen in the real code, with a body placed by hand:

| Scene | Start | Moving | Went to |
| --- | --- | --- | --- |
| `step`, beside the ledge | y = 5.015 | rising at 0.6 blocks/s, walking into the ledge | y = 8 |
| `ceiling`, beside the roof | y = 4.985 | falling from rest, walking under the roof | y = 2 |

The x move had the same fault, since the y move is inset at the sides. In `gap`, a body at (5.982, 6.5), moving right at 1 block/s with no key held, went to x = 4.

## Decisions

The first two were proposed when this was written, and the rest settled while building it, on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| The face to snap to | The one on the side the body was on before the y move. Not the nearest face: a fast fall can pass a tile's middle in one tick |
| A rising body put back on a ledge | It keeps its velocity and isn't grounded, as proposed: it is moving away from the face. It rises a little further and lands a few ticks later. Grounded, it could jump again in the air |
| A falling body put back under a roof | Inferred: the same, the other way up. It keeps its velocity and isn't grounded, so it goes on falling (mirrors the row above) |
| Which side it was on | The side of the tile that the x pass's `inset` of the box is on, so the rule covers exactly the overlaps that the x move lets through |
| A body already deeper in a tile than `skin` | Inferred: on neither side, so its velocity decides, as before (mirrors the spec's [edge cases](../spec/movement.md#edge-cases)) |
| The same fault on x | Fix it too, with the same rule (the owner, 2026-12-24) |
| Which side it was on, on x | Inferred: the side of the tile that the y pass's `inset` of the box is on (mirrors the row above, in `game/crates/sim/src/scene.rs`) |
| Movement values | `gravity`, `walk_speed`, `jump_speed` and `skin` stay as they are |

## Steps

- [x] Add tests that fail today: the two cases above, in the `step` and `ceiling` [test scenes](../spec/debug-tools.md#test-scenes).
- [x] Make the y move snap to the face on the side the body came from.
- [x] Settle what a rising body put back on a ledge does: keep rising or stop, and whether it is grounded. The proposal is that it keeps its velocity and isn't grounded, since it is moving away from the face.
- [x] Check that nothing else changed: the state digests of every test scene, held left, right and up, are the same before and after.
- [x] Fix the same fault in the x pass, with the same `before` rule: tests that fail first, from both sides, then the fix. Play stays the same.
- [ ] Checked by the owner in the running game: walking off and jumping onto ledges, and jumping under a low roof ([the list](#to-check-in-the-running-game)). An agent can't open the window.
- [x] Update the feature doc (its Gotchas describe the fault), the spec's [collision](../spec/movement.md#collision) section, the [feature map](../feature-map.md), and CHANGELOG.md if a player would notice.

## To check in the running game

From `game/`. The game opens fullscreen. Nothing should feel different from before.

- [ ] `cargo run -- --test-scene step`. Walk into the step, jump onto it, and walk off it, a few times.
- [ ] `cargo run -- --test-scene ceiling`. Jump under the roof, and walk and jump in and out from under both ends.
- [ ] `cargo run -- --test-scene gap`. Walk off the edge and let go at different places, and jump the gap.

## Files

- `game/crates/sim/src/scene.rs`: `SceneMap::handle_collisions` picks the face, and `inset` holds `skin`
- `game/crates/sim/src/movement.rs`: `Movement::update` makes the moves and calls it
- `game/crates/sim/src/movement/tests.rs`, `game/crates/sim/src/scene/tests.rs`

## Notes

- 2026-12-23: found while planning the test scenes. A jump from standing rises 2.66 blocks, so its top isn't within `skin` of a tile's edge.
- 2026-12-23: the collision code is in one place now, `SceneMap::handle_collisions`. It was given only the box after the move; the fix adds the one before it.
- 2026-12-23: this should come before `data-params-file`, whose `--data` makes the jump easy to change.
- 2026-12-23: fixed. The two tests of the cases above failed first, with a body one block tall: it went to y = 8 beside the ledge, and to y = 3, on top of the roof, beside the roof. The 74 headless runs that `debug-tools-overlay` compared are the same line for line before and after.
- 2026-12-23: CHANGELOG.md has no line, since play doesn't reach the fault. The feature map needed no change: no file was added.
- 2026-12-24: fixed on x. The two new tests failed first: a body half a block wide went from x = 5.982 to 4.5, and one a block wide from 10.001 to 12. The 74 headless runs, 2 scripts and 11 pictures are the same before and after.
- 2026-12-24: tried other values with `--data`, walking off the left ledge in `gap`. Before the fix, with the key let go near the edge, `walk_speed` within 3% of the first number and 500 runs each: 7 with `friction` 25 snapped in 0 runs, 7 with 20 in 2, 7 with 15 in 0, 7 with 13 in 2, 5 with 10 in 10, 4 with 5 in 58, 2 with 2 in 191. With the key held, about 0.4 or slower snapped too. After the fix none did, and only the runs that had snapped were different.
