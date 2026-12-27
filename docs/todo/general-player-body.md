# general-player-body

Finish the player's kind of body as the notes describe it: it turns without snapping, and its swings and parries cost stamina. That body is shared by the player, the dummy and later enemies the player's size, so they all change together. Giants have another kind of body and aren't part of this.

- **Feature:** `general` (kinematics, combat, rendering, data, debug-tools)
- **Added:** 2026-12-26
- **Progress:** 0/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player turns back and forth with the axe in hand, at a walk and in the air, and the turn can be seen while the controls feel no later than now. Swings and parries use up stamina, which comes back. The owner says that both feel right.

## What is settled

- The Turning, Stamina, Kinds of enemy and Player's swings rows in [decisions](../decisions.md#decisions).
- What this kind of body is: [two kinds of body](../notes/giants.md#two-kinds-of-body). The hitbox leads, the limbs are posed to match at once, and it has one `hp`. All of that is built, and stays.
- How a turn should look, as a proposal: [turning](../notes/turning.md#how-the-body-turns), and [the player's rules](../notes/turning.md#the-player).

## Before starting

Four [open questions](../decisions.md#open-questions) have to be answered first, with `/resolve`: Q24 and Q25 before the steps on turning, Q26 and Q27 before those on stamina.

## Steps

Turning:

- [ ] Write the turn into the [kinematics spec](../spec/kinematics.md#facing): its state, how long it takes, a second turn during the first, and a turn as a move, a stumble, a fall or a ledge begins
- [ ] `sim`: each creature has how far its body has turned, apart from `Creature::facing`, which still changes in the tick of the press. The length is a field in `game/assets/config/params.ron`. Tests: a turn back during a turn starts from where the body is, both ways mirror each other, and the walk is the same as before
- [ ] `sim`: the head, torso, limbs and weapon are placed by it, in `Creature::parts` and in `Creature::between`. Knees and elbows don't pop
- [ ] `render`: a part's sprite is mirrored as the part passes the middle, and so is the weapon's
- [ ] Combat: a strike's turn is over before its `active` ticks, and hits land where the turning body is drawn. Tests with the sword, which has the shortest `startup` of a strike, and with the dummy, which turns as it starts a swing

Stamina:

- [ ] Write it into the [combat spec](../spec/combat.md#moves), then build it in `sim`: a move's file has its cost, and a swing or parry starts if any stamina is left and takes it to 0 at the least. It comes back over time. Jumps and the ledge climb are free. Tests for each
- [ ] Show it in play, as Q27 settles, and in the state dump and the overlay

Both:

- [ ] A script for each, played by a test, and headless pictures of a turn tick by tick, with the axe and with the sword
- [ ] Checked in the running game by the owner: turning at a walk and in the air, and `duel` with both weapons
- [ ] Update the feature docs, the specs, the feature map, [decisions](../decisions.md), [roadmap](../roadmap.md) and CHANGELOG.md

## Not in this todo

- Giants, their turn, and holding on to one, with what that costs in stamina.
- Enemies the player's size that decide for themselves. They will use this body, but need a mind and movesets.
- What is already built from [scale-and-movement](../notes/scale-and-movement.md): the scale, the walk and jump, the one-block steps, the ledge climb and the light swings.
- The legs in the air and the frozen look of a stumble after a parry ([kinematics](../spec/kinematics.md#deferred)). The notes don't cover them.

## Files

- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`
- `game/assets/soulrend/moves/`
- `game/crates/data/src/params.rs`, `game/crates/data/src/moves.rs`
- `game/crates/sim/src/creature.rs`, `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/kinematics/pose.rs`, `game/crates/sim/src/kinematics/parts.rs`
- `game/crates/sim/src/combat.rs`, `game/crates/sim/src/combat/sweep.rs`, `game/crates/sim/src/fall.rs`, `game/crates/sim/src/dummy.rs`
- `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/stats.rs`, `game/crates/sim/src/player/attributes.rs`
- `game/crates/render/src/creature.rs`, `game/crates/render/src/overlay.rs`
- `game/crates/game/src/headless.rs`, `game/crates/game/src/in_game.rs`
- `game/crates/game/tests/scripts/`, `game/crates/game/tests/headless.rs`

## Notes

- 2026-12-26: a turn isn't only a matter of drawing. [Hits](../spec/combat.md#hits) read the same `Creature::parts` as drawing does, so the turn is state in `sim`, and is in the digest.
- 2026-12-26: `soulrend:sword/slash` has a `startup` of 10 ticks, so a turn of 6 to 8 fits before any strike's blow. The parries have 1 and 2, before the weight, so a turn doesn't fit before those (Q25).
- 2026-12-26: `Stats` has `stamina`, `Attributes` has `max_stamina` and `stamina_regen`, and the params file has their values, but nothing uses them: `Stats::update` is never called. They are the player's alone, so the dummy has none (Q26).
