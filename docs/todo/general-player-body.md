# general-player-body

Finish the player's kind of body as the notes describe it: it turns without snapping, and its swings and parries cost stamina. That body is shared by the player, the dummy and later enemies the player's size, so they all change together. Giants have another kind of body and aren't part of this.

- **Feature:** `general` (kinematics, combat, rendering, menus, data, debug-tools)
- **Added:** 2026-12-26
- **Progress:** 9/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player turns back and forth with the axe in hand, at a walk and in the air, and the turn can be seen while the controls feel no later than now. Swings and parries use up stamina, which comes back. The owner says that both feel right.

## Decisions

Settled on 2026-12-26. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| How the body turns (Q24) | Each part turns by itself, from 1 through 0 to -1, which multiplies how far forward the part and its joints are. They start in order: head, torso, arms, weapon. A sprite is mirrored as its part passes 0 |
| Length of a turn | 8 ticks for the whole body, as a first value to tune |
| A turn cut off | It goes on to its end during a stumble, a fall or a ledge catch, as during a move |
| A parry pressed during a turn (Q25) | It works at once, by `Creature::facing`, and the body finishes its turn meanwhile. No parry rule changes |
| Who has stamina (Q26) | Every creature with this kind of body, the dummy too. `stamina` moves from `Stats` to `Creature`, as `hp` did |
| How stamina comes back (Q26) | Quickly, after a pause that counts from the end of the last swing or parry, its recovery included. First values to tune, of 100: a pause of 45 ticks, 40 points per second, and a cost of 12 for the sword's slash, 25 for the axe's overhead and 10 for a parry |
| A heavier weapon's cost (Q26) | `weight_index` multiplies the cost in a move's file, as it does `damage`. So the axe's files have about 17 for the overhead and 7 for the parry, which come to about 25 and 10 |
| How stamina is shown (Q27) | Two bars in a corner of the screen in play, `hp` over stamina, for the player only. Enemies show nothing for now |
| A press at 0 stamina | Nothing starts, and the stamina bar flashes |

## What was settled before

- The Turning, Stamina, Kinds of enemy and Player's swings rows in [decisions](../decisions.md#decisions).
- What this kind of body is: [two kinds of body](../notes/giants.md#two-kinds-of-body). The hitbox leads, the limbs are posed to match at once, and it has one `hp`. All of that is built, and stays.
- The reasoning behind the turn: [turning](../notes/turning.md#how-the-body-turns), and [the player's rules](../notes/turning.md#the-player). The steps below follow them.

## Steps

Turning:

- [x] Write the turn into the [kinematics spec](../spec/kinematics.md#facing): its state, how long it takes, a second turn during the first, and that it goes on through a move, a stumble, a fall and a ledge catch
- [x] `sim`: each creature has how far each group of its parts has turned (Q24), apart from `Creature::facing`, which still changes in the tick of the press. The length is a field in `game/assets/config/params.ron`. Tests: a turn back during a turn starts from where the body is, both ways mirror each other, and the walk is the same as before
- [x] `sim`: the head, torso, limbs and weapon are placed by it, in `Creature::parts` and in `Creature::between`. Knees and elbows don't pop
- [x] `render`: a part's sprite is mirrored as the part passes the middle, and so is the weapon's
- [x] Combat: a strike's turn is over before its `active` ticks, and hits land where the turning body is drawn. Tests with the sword, which has the shortest `startup` of a strike, with the dummy, which turns as it starts a swing, and with a parry pressed in the tick of a turn

Stamina:

- [x] Write it into the [combat spec](../spec/combat.md#moves), then build it in `sim`: a move's file has its cost, which `weight_index` multiplies, and a swing or parry starts if any stamina is left and takes it to 0 at the least. It comes back as the Decisions say (Q26), for every creature. Jumps and the ledge climb are free. Tests for each
- [x] Show it in play, in a bar under one for `hp` (Q27) that flashes at a refused press, and in the state dump and the overlay

Both:

- [x] A script for each, played by a test, and headless pictures of a turn tick by tick, with the axe and with the sword
- [ ] Checked in the running game by the owner: turning at a walk and in the air, and `duel` with both weapons
- [x] Update the feature docs, the specs, the feature map, [decisions](../decisions.md), [roadmap](../roadmap.md) and CHANGELOG.md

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
- 2026-12-26: `soulrend:sword/slash` has a `startup` of 10 ticks, so a turn of 8 fits before any strike's blow. The parries have 1 and 2, before the weight, so a turn doesn't fit before those, and goes on during them.
- 2026-12-26: `Stats` has `stamina`, `Attributes` has `max_stamina` and `stamina_regen`, and the params file has their values, but nothing uses them: `Stats::update` is never called. They are the player's alone today, so the dummy has none.
- 2026-12-26: How the body turns (Q24). Considered each part by itself, the whole body squashed and mirrored at once, and only the pose moving with the sprites mirrored in one tick. The first won: the axe neither flips nor flattens with the body, and giants can use the same rule.
- 2026-12-26: Stamina (Q26). Considered every creature with a pause and a quick return, every creature at a steady rate, and the player alone. The first won: one rule holds for both sides of a duel, and stopping is a choice.
- 2026-12-26: Showing stamina (Q27). Considered bars in a corner, a small bar by each creature while it isn't full, and the pose alone. The first won: what the player weighs before every swing is exact and always in one place.
- 2026-12-26: A parry during a turn (Q25). Considered that it works at once, waits for the turn, or hurries it. The first won: the controls stay instant, and the picture is behind the rule for a tenth of a second at most.
- 2026-12-26: the dummy swings every 120 ticks, and the axe's overhead takes 69. After the pause of 45 that leaves 6 ticks to refill, about 4 points of the 25 spent. So it is nearly out after a few swings, but by these values it always has a little left, and never misses a swing.
- 2026-12-27: everything but the owner's check is built. To play it, from `game/`: `cargo run -- --test-scene flat` for turning, and `cargo run -- --test-scene duel` for a fight, with 1 for the axe and 2 for the sword. `poses.turn`, `player.attributes.stamina_regen` and `player.attributes.stamina_pause` in the params file, and `cost` in a move's file, are the numbers to tune.
- 2026-12-27: an axe swing really takes 25.5 and its parry 10.5: 17 and 7 times the `weight_index` of 1.5. So four swings empty a full bar.
