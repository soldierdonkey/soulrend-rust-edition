# kinematics-rework

Finish the kinematics rework that the last commits before the restructure began. Until it lands, creating an instance panics and the player isn't drawn.

- **Feature:** `kinematics` ([doc](../features/kinematics.md))
- **Added:** 2026-12-22
- **Progress:** 0/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** creating an instance starts play, and the player is drawn as a body that walks.

## Open questions

- The format: [Q4](../decisions.md#q4-what-is-the-kinematics-format). Blocks every other step.

## Steps

- [ ] Settle [Q4](../decisions.md#q4-what-is-the-kinematics-format) with `/resolve`, and write the answer into [the spec](../spec/kinematics.md).
- [ ] Write the asset files the new types need: `soulrend:test` and its torso, leg set, arm pairs, limbs, segments and joints. `embedded_assets_parse` passes with `soulrend:test` off `KNOWN_BROKEN`. This alone makes creating an instance work.
- [ ] A test that `Player::new` works and its size is 0.5 x 1 blocks.
- [ ] Build `KinematicsData` from the registry in `Creature::new`.
- [ ] Solve a limb: from a hip or shoulder and a target, the angles of its upper and lower segments. In `sim`, with tests for a reachable target, one too far and one too close.
- [ ] Step the legs with the walk, using `walk_speed` and `friction` from `LegSetRegistryData`, in `Creature::update`. Make `Player::move_player` call it.
- [ ] Draw the segments and joints in `draw_player`, joints on top.
- [ ] Decide what happens to `kinematics.rs.disabled`, `assets/soulrend/pose/` and `assets/test/demo/`, with the owner, once nothing is needed from them.
- [ ] Checked in the running game.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `crates/data/src/kinematics.rs`
- `crates/sim/src/kinematics.rs`, `crates/sim/src/kinematics.rs.disabled`
- `crates/sim/src/creature.rs`, `crates/sim/src/player.rs`
- `crates/render/src/player.rs`
- `assets/soulrend/kinematics/`, and new folders beside it
- `crates/data/src/assets.rs` (`KNOWN_BROKEN`)

## Notes

- 2026-12-22: the steps after the first are inferred from the types and their comments. Check them against the owner's plan when Q4 is settled.
