# main-loop-fixed-tick

Step the simulation at a fixed rate and separate it from input and drawing. Today `InGameState::in_game` reads keys, moves the player by the frame time and draws, all in one call, so nothing can run it without a window and no two runs are the same.

- **Feature:** `main-loop` ([doc](../features/main-loop.md))
- **Added:** 2026-12-22
- **Progress:** 0/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** the same actions give the same positions at any frame rate, a test shows it, and play looks as smooth as before.

## Open questions

- The tick rate: [Q2](../decisions.md#q2-what-is-the-tick-rate). Blocks the steps that run ticks.

## Steps

- [ ] Settle [Q2](../decisions.md#q2-what-is-the-tick-rate) with `/resolve`.
- [ ] Add `sim::step`: one tick over a simulation state in `sim` (the player and the environment), given `Actions`. Move that state out of `InGameState`, which keeps it as a field.
- [ ] Move the making of a new instance out of `instance_creator` into `sim`, so the menu and a headless run make the same one.
- [ ] Split `in_game` into reading input, stepping, and drawing.
- [ ] Run ticks from an accumulator in the main loop. Cap the ticks in one frame and drop the rest, so a stall doesn't snowball.
- [ ] Keep a press that falls between two ticks: `dash` is `is_key_pressed`, true for one frame only.
- [ ] Draw between the last two ticks by the accumulator's remainder, so motion is smooth at any frame rate.
- [ ] Tests: 600 ticks twice give equal states, and one stall of 100 ms doesn't pass the player through a tile.
- [ ] Checked in the running game, on the owner's display.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `crates/sim/src/step.rs` (new)
- `crates/game/src/main.rs`, `crates/game/src/state.rs`, `crates/game/src/in_game.rs`
- `crates/game/src/menu/instance_creator.rs`
- `crates/render/src/scene.rs`, `crates/render/src/player.rs`

## Notes

- 2026-12-22: `Player::new` panics until [kinematics-rework](kinematics-rework.md) step 2 lands. The tests can build the player's `Movement` by hand, as `crates/sim/src/movement/tests.rs` does.
