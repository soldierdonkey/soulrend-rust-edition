# main-loop-fixed-tick

Step the simulation at a fixed rate and separate it from input and drawing. Today `InGameState::in_game` reads keys, moves the player by the frame time and draws, all in one call, so nothing can run it without a graphics driver and no two runs are the same.

- **Feature:** `main-loop` ([doc](../features/main-loop.md))
- **Added:** 2026-12-22
- **Progress:** 10/11 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** the same actions give the same positions at any frame rate, a test shows it, and play looks as smooth as before.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| Ticks in one frame | At most 6, as built (`MAX_TICKS`) |
| A tap on W shorter than a tick | It counts as a jump: the press is kept for the next tick, as `dash` is |

## Steps

- [x] Settle the tick rate: 60 Hz (the Tick row in [decisions](../decisions.md#decisions)).
- [x] Add `sim::step`: one tick over a simulation state in `sim` (the player and the environment), given `Actions`. Move that state out of `InGameState`, which keeps it as a field.
- [x] Move the making of a new instance out of `instance_creator` into `sim`, so the menu and a headless run make the same one.
- [x] Split `in_game` into reading input, stepping, and drawing.
- [x] Run ticks from an accumulator in the main loop. Cap the ticks in one frame and drop the rest, so a stall doesn't snowball.
- [x] Keep a press that falls between two ticks: `dash` is `inputs.is_pressed(Key::R)`, true for one frame only.
- [x] Draw between the last two ticks by the accumulator's remainder, so motion is smooth at any frame rate.
- [x] Tests: 600 ticks twice give equal states, and one stall of 100 ms doesn't pass the player through a tile.
- [x] Keep a tap on W that starts and ends between two ticks, so that the next tick jumps. Test it, and correct the Keys paragraph in [the spec](../spec/main-loop.md#the-tick).
- [ ] Checked in the running game, on the owner's display.
- [x] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/sim/src/step.rs`, `game/crates/sim/src/step/tests.rs`
- `game/crates/sim/src/instance.rs`, `game/crates/sim/src/instance/tests.rs`
- `game/crates/sim/src/environment.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/kinematics.rs`
- `game/crates/game/src/app.rs`, `game/crates/game/src/frame.rs`, `game/crates/game/src/state.rs`, `game/crates/game/src/in_game.rs`
- `game/crates/game/src/tick_clock.rs`, `game/crates/game/src/controls.rs`, `game/crates/sim/src/player/actions.rs`
- `game/crates/game/src/menu/instance_creator.rs`
- `game/crates/render/src/scene.rs`, `game/crates/render/src/player.rs`

## Notes

- 2026-12-23: Inferred: the kept press of W is a field of its own, `Actions::jump` (mirrors `Actions::dash`). `vertical` stays what is held, so a tap followed by S gives the tick both, and `--hold up` works as before.
- 2026-12-23: only the look in the running game is left. It is for the owner:
  - Walking both ways, starting and stopping look as smooth as before, at 60 Hz and on a faster display.
  - The ground and the player don't shake against each other once the view follows the player.
  - Turning at full speed: the knees swap at once, and no foot flicks into the ground.
  - Planted feet don't slide while running.
  - Jumps and landings have no judder, and jumps don't feel later than before. Quick taps on W all jump.
  - Just after making an instance, the player stands on the ground with bent knees.
  - After minimising the window in play and bringing it back, the player isn't in the ground.
- 2026-12-23: Inferred: between two ticks each limb's end is averaged and the limb is bent again to reach it, with the new facing (mirrors `LegSet::update`, which places a foot and then poses the leg, and [facing](../spec/kinematics.md#facing), where the bend swaps at once). Averaged angles fail three of the tests.
- 2026-12-23: drawing between ticks is built before the accumulator, and both are switched on in one commit, so that motion is even at every commit.
- 2026-12-23: Inferred: `Instance` counts its ticks (mirrors the state dump in [headless-render](../spec/headless-render.md), which prints the tick).
- 2026-12-23: Inferred: `TICK_TIME` is in `game/crates/sim/src/step.rs`, not `consts.rs` (mirrors rule 9: `consts.rs` is for sizes, and movement's numbers are in `sim` beside their use).
- 2026-12-23: Inferred: `Movement`, `Creature` and `KinematicsData` still take the length of the step as `dt` (mirrors `game/crates/sim/src/kinematics/tests.rs`, which steps at several lengths). In play it will always be `TICK_TIME`.
- 2026-12-23: Inferred: the simulation state is `sim::instance::Instance` (mirrors the term in [docs/README.md](../README.md#terms)), in a file of its own (mirrors `game/crates/sim/src/world.rs`). It derives `PartialEq` all the way down, so tests can compare two.
- 2026-12-23: Inferred: the axe in the head slot is part of a new instance (mirrors what `instance_creator` did).
- 2026-12-23: Inferred: a new instance's player is posed standing by `Creature::stand` (mirrors the first frame of play so far, which always followed an update). With ticks, a frame can be drawn before the first one.
- 2026-12-23: the player's limbs are drawn from angles that change every tick, so the step that draws between two ticks has to settle what they do. Averaging them isn't always right: both angles of a limb can jump by 2π together ([bending a limb](../spec/kinematics.md#bending-a-limb)), and a turn swaps the bend at once ([facing](../spec/kinematics.md#facing)).
- 2026-12-22: `Player::new` works. The tests can also build the player's `Movement` by hand, as `game/crates/sim/src/movement/tests.rs` does.
