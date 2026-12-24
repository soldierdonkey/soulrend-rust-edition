# movement-snap-to-far-side

A body moving slowly up or down beside a tile can snap to the tile's far side, up to 3 blocks away. Play doesn't reach it with today's jump, but a change to `gravity` or `jump_force` could, so fix it before anyone tunes the jump.

- **Feature:** `movement` ([doc](../features/movement.md))
- **Added:** 2026-12-23
- **Progress:** 0/6 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** a body that enters a tile's column while it overlaps the tile by less than `skin` stays at the face it came from, tests show it from both sides, and the other movement tests pass unchanged.

## The fault

The x move is inset by `skin` (0.02 blocks) at the top and bottom, so a body can move into a tile's column while it overlaps that tile by less than `skin`. The y move has no such inset. It finds the overlap and picks a face by the direction of `velocity.y` alone: rising snaps the body under the tile, and falling snaps it on top. If the body came from the other side, that is the far face. It needs a vertical speed under about 1.2 blocks/s (`skin` in one tick), or one tick carries the body clear of the overlap.

Both were seen in the real code, with a body placed by hand:

| Scene | Start | Moving | Went to |
| --- | --- | --- | --- |
| `step`, beside the ledge | y = 5.015 | rising at 0.6 blocks/s, walking into the ledge | y = 8 |
| `ceiling`, beside the roof | y = 4.985 | falling from rest, walking under the roof | y = 2 |

## Decisions

Proposed on 2026-12-23 when this was written. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| The face to snap to | The one on the side the body was on before the y move. Not the nearest face: a fast fall can pass a tile's middle in one tick |
| Movement values | `gravity`, `walk_speed`, `jump_force` and `skin` stay as they are |

## Steps

- [ ] Add tests that fail today: the two cases above, in the `step` and `ceiling` [test scenes](../spec/debug-tools.md#test-scenes).
- [ ] Make the y move snap to the face on the side the body came from.
- [ ] Settle what a rising body put back on a ledge does: keep rising or stop, and whether it is grounded. The proposal is that it keeps its velocity and isn't grounded, since it is moving away from the face.
- [ ] Check that nothing else changed: the state digests of every test scene, held left, right and up, are the same before and after.
- [ ] Checked in the running game: walking off and jumping onto ledges, and jumping under a low roof.
- [ ] Update the feature doc (its Gotchas describe the fault), the spec's [collision](../spec/movement.md#collision) section, the [feature map](../feature-map.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/sim/src/scene.rs`: `SceneMap::handle_collisions` picks the face, and `inset` holds `skin`
- `game/crates/sim/src/movement.rs`: `Movement::update` makes the moves and calls it
- `game/crates/sim/src/movement/tests.rs`, `game/crates/sim/src/scene/tests.rs`

## Notes

- 2026-12-23: found while planning the test scenes. A jump from standing rises 2.66 blocks, so its top isn't within `skin` of a tile's edge.
- 2026-12-23: the collision code is in one place now, `SceneMap::handle_collisions`. It is given the box after the move, and not where it was before, which the fix needs.
- 2026-12-23: this should come before [data-params-file](data-params-file.md), whose `--data` makes the jump easy to change.
