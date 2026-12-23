# kinematics-rework

Finish the kinematics rework that the last commits before the restructure began. Until it lands, creating an instance panics and the player isn't drawn.

- **Feature:** `kinematics` ([doc](../features/kinematics.md))
- **Added:** 2026-12-22
- **Progress:** 1/13 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** creating an instance starts play, and the player is drawn as a body that walks.

## Steps

### Part 1: creating an instance works

- [x] Settle the format, and write it into [the spec](../spec/kinematics.md#the-files): the Kinematics format, Body sizes and Held weapon rows in [decisions](../decisions.md#decisions).
- [ ] Read RON: the loader takes `.ron` files beside `.json` ones, by the same type folders and keys ([data](../spec/data.md#from-json-to-ron-planned)). Turn on `implicit_some`, so an optional field is written as its plain value. `AssetError` stops saying JSON. A test parses one value from both formats.
- [ ] Bring the types up to the spec:
  - Add `HeadRegistryData` (`width`, `height`, `weight`, `sprite`) with its registry and type folder, and `head: Option<String>` on the body.
  - Say in the comments that sizes and lengths are in blocks. `Movement::new` stops dividing by `TILE_SIZE`, and `draw_player` multiplies by it.
  - Take `weapon` out of `ArmPairRegistryData`. `ArmPair` in `sim` gets `weapon: Option<HeldWeapon>`.
- [ ] Write the player's body in RON, all under the key `soulrend:test`: the body, torso, head, leg set and arm pair; four limbs; and the segments and joints they share. Take the sizes from `test.json`, divided by 128, and delete it. Take `soulrend:test` off `KNOWN_BROKEN`, and `embedded_assets_parse` passes.
- [ ] Tests: `Player::new` works and its size is 0.5 x 1 blocks, and every key the body names is registered.
- [ ] Checked in the running game: creating an instance starts play, and walking, jumping and landing work. The player is still not drawn. Update the docs that say it panics (`README.md`, [main-loop](../spec/main-loop.md#edge-cases), [kinematics](../spec/kinematics.md)) and CHANGELOG.md.

### Part 2: the player is drawn

After [rendering-wgpu](rendering-wgpu.md), so that limbs are only ever drawn with wgpu (the Rewrite order row in [decisions](../decisions.md#decisions)).

- [ ] Build `KinematicsData` from the registry in `Creature::new`.
- [ ] Solve a limb: from a hip or shoulder, a target and the way it bends, the angles of its upper and lower segments. In `sim`, with tests for a reachable target, one too far and one too close.
- [ ] Step the legs with the walk, using `walk_speed` and `friction` from `LegSetRegistryData`, in `Creature::update`. Make `Player::move_player` call it. The creature keeps which way it faces, which decides how knees and elbows bend. Arms hang at rest.
- [ ] Draw the torso, the head on top of it, the segments, and the joints over them, in `draw_player`. It takes the body from the creature's `kinematics_id`; today it always looks up `soulrend:test`.
- [ ] Decide what happens to `kinematics.rs.disabled`, `game/assets/soulrend/pose/` and `game/assets/test/demo/`, with the owner, once nothing is needed from them.
- [ ] Checked in the running game.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/Cargo.toml`, `game/crates/data/Cargo.toml` (`ron`)
- `game/crates/data/src/assets.rs`: the loader, the head's registry, `KNOWN_BROKEN`
- `game/crates/data/src/kinematics.rs`
- `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/kinematics.rs.disabled`
- `game/crates/sim/src/creature.rs`, `game/crates/sim/src/player.rs`, `game/crates/sim/src/movement.rs`
- `game/crates/render/src/player.rs`
- `game/assets/soulrend/kinematics/`, and `torso/`, `head/`, `legs/`, `arms/`, `limbs/`, `segments/` and `joints/` beside it (new)

## Notes

- 2026-12-22: the steps of part 2 are inferred from the types and their comments. Check them against the owner's plan.
- 2026-12-22: updated for the settled format and split around the wgpu rewrite. The head's fields and its place on top of the torso are proposals.
- 2026-12-22: `test.json` names sprites that don't exist. The keys of the textures in `game/assets/test/limbs/` leave the folder out: `test:basalt_top`, `test:deepslate` and `test:acacia_log`. `iron_bars`, `deepslate_bricks` and `reinforced_deepslate_top` aren't in `game/assets/`.
