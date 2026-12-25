# general-first-fight

Build the first fight: the player swings an axe at a dummy, and the dummy swings back and can be parried. Moves are authored as data; the weapon's path, the parry's rules and a balance number decide what comes of them. It follows the kinematics of the owner's other project, *a-tally-of-those-who-died*, cut down for 2D and for platforming.

- **Feature:** `general` (movement, kinematics, items, debug-tools, and a new feature, `combat`)
- **Added:** 2026-12-25
- **Progress:** 0/14 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player hits a dummy with an overhead axe swing and it flinches, stumbles or falls by how hard it was hit; the player parries the dummy's own swing, or is hit by it; and the owner says it feels right.

**Run `/resolve` on this before starting:** the [open questions](#open-questions) change what is built.

## Decisions

Settled on 2026-12-25. Change them here if the plan changes. Step 1 moves them to [decisions](../decisions.md).

| Topic | Decision |
| --- | --- |
| Parries | Decided by rules, not by physical contact between weapons |

## Design

This is the agent's proposal, apart from the decision above. Names are proposals too.

### What stays

The hitbox stays in charge of where a creature is: walking, jumping and tile collision don't change, and a pose never moves or resizes it. Physics never drives a creature on its feet. The [walk](../spec/kinematics.md#the-walk) and `solve_limb` are used as they are.

### Poses

A pose sets, for a creature facing right: how far the torso leans about the hips, where each hand is from its shoulder, the held weapon's angle, and, if it says so, where the feet are. Facing left mirrors it. A part that a pose leaves out does what it does today, so the legs go on walking.

- The shoulders and the head turn with the lean. The hips don't move.
- A pose is blended from the last one by the ends of the limbs, never by their angles, as [between two ticks](../spec/kinematics.md#between-two-ticks) already does. The lean and the weapon's angle go the short way round.
- The weapon is `ArmPair::weapon`, which nothing draws yet. A hand holding it is `Controlled`.

### Moves

A move is a RON file with:

| Field | What it is |
| --- | --- |
| `startup`, `active`, `recovery` | Phases, in ticks |
| `poses` | Key poses, each at a tick |
| `line` | `High`, `Mid` or `Low`: where a strike comes in |
| `damage`, `push` | What a hit does, before the weapon's weight |
| `own_push` | What the swing does to its owner's balance if it hits nothing |
| `reach` | How far a step can catch the owner during each phase, as a fraction |
| `parry` | For a parry only: the ticks in which it works, and the lines it covers |

- Facing is locked from the first tick to the last, so the body never flips in mid-swing.
- A move can't be cancelled. A press during one is dropped.
- A stumble or a fall ends it.
- `weight_index` scales the phases and `push`: a heavier weapon is slower and hits harder.
- The axe's moves are named by its `moveset`. `test:iron_axe` already names `soulrend:movesets/axe`, but no such file exists. `MovesetRegistryData`, `WeaponMoveset`, `WeaponMove` and `WeaponMoveData` are unused; the new types replace them.

### Hits

In the active phase, the weapon's edge sweeps an area between where it was last tick and where it is now. A creature is hit if the area meets one of its posed parts, and the part met first is the one hit. So ducking or leaning out of the way works because the body isn't there.

- A swing hits each creature at most once.
- Tiles don't stop a weapon.
- Every creature moves first, then all hits are found, then all are applied. So two swings can land in the same tick, and the order of the creatures never matters.
- A hit takes `hp`, and adds to the target's push.

### Parries

For each strike that would hit, the rules are checked in this order. It is parried if all hold, and is an ordinary hit if any doesn't:

1. The defender is in its parry's working ticks.
2. The defender faces the attacker.
3. The parry covers the strike's `line`.

The weapons don't have to touch. What a parry does to the attacker is [Q1](#open-questions). The state dump says which rule failed, so a missed parry can be explained.

### Balance

In a side view, balance is one number per creature. It counts what hits and swings add, and never walking or jumping, so moving about costs nothing.

- **`push`**, in blocks per second, positive to the right, is what hits and swings have added. It dies away over time.
- **How far it carries the creature** is `push / ω`, with `ω = √(gravity / h)` and `h` the height of the hips. With today's gravity of 22 and `h` near 1 block, `ω` is about 4.7 per second, so a push of 2 carries it about 0.4 blocks.
- **The state** follows from that distance:

| Distance | State | What happens |
| --- | --- | --- |
| Within the feet | `Controlled` | The torso and arms flinch, and the move goes on |
| Within a step | `Perturbed` | One foot steps to catch it, and the move goes on |
| Beyond a step, from its own swing | `Stumbling` | The move ends. It steps until it has caught itself, and can't act |
| Beyond a step, from anything else | `Falling` | It falls |

- Each boundary has two thresholds, one to enter and one to leave, so a state doesn't flicker.
- A hit during a stumble is read as "anything else", so a missed heavy swing is a real opening.
- In the air there are no feet to stand on: a hit only adds push, and the state is read on landing.

### Falls

`Falling` lets go of the pose until the body lies still, then a get-up pose brings it back. The hitbox follows the body. How the body falls is [Q2](#open-questions). Until step 11, `Falling` is a long stumble, so everything before it can be judged first.

### The dummy

A second creature with the player's body and no mind. In one test scene it stands. In another it repeats one swing at a fixed interval, so parries can be practised and tested. `Instance` holds one player today; it gets a list of creatures, in a fixed order, which the digest and the overlay cover too.

## Open questions

Most consequential first.

- **Q1: What does a parry do to the attacker?**
  - (a) Its move ends and it stumbles for a set time, whatever its weight.
  - (b) It takes a push from the parry, and balance decides: a dagger's owner may stumble while a hammer's only steps.
  - **Recommended: (a).** A parry is a risk, and the reward should be the same every time. Heavy enemies can resist it later, by data.
- **Q2: How does a body fall?**
  - (a) Our own small simulation: a point at each joint, fixed lengths between them, stopped by solid tiles.
  - (b) The library `rapier2d`.
  - (c) Authored falls, with no simulation.
  - **Recommended: (a).** Its state is plain data, which `Instance`'s comparison, the digest and replays need. (b) is more capable, but its world has to be fitted into all three. (c) looks wrong on ledges and steps.
- **Q3: Does a push move the hitbox?** If so, a hit can knock a creature off a ledge, and the **Physics** row in [decisions](../decisions.md) has to say that hits push, though bodies still don't. **Recommended: yes**, through the ordinary tile collision. Otherwise the feet step and the body stays in place.
- **Q4: Can a creature walk and jump during a move?** **Recommended:** it walks slowly in startup and recovery, by a fraction in the move's file, stands in the active phase, and can't jump. A swing begun in the air keeps its flight.
- **Q5: What does the player press?** **Recommended:** left mouse button for a strike, right for a parry. `Inputs` only knows the left button today. Each is a press in `Actions`, so replays can have it.
- **Q6: What happens at 0 `hp`?** **Recommended:** the dummy falls and gets up with full `hp`, and the player's `hp` stops at 1. Death is a decision for the roguelite loop, not for this todo.

## Steps

Each step ends with `./scripts/check.sh` and the headless command for its kind of change ([AGENTS.md](../../AGENTS.md#rules), rule 7).

- [ ] 1. Docs first: rows in `docs/decisions.md`, `docs/features/combat.md` and `docs/spec/combat.md`, with what isn't built marked **(planned)**, and `combat` in the feature index and the map. Add move, pose, parry and push to the terms.
- [ ] 2. Poses: the type, its registry, blending, mirroring, the lean and the drawn weapon. Look at pictures of one pose facing each way. With no pose set, every picture is the same to the byte as before.
- [ ] 3. More than one creature in an `Instance`, covered by the digest, the state dump, drawing and the overlay. A test scene with a standing dummy.
- [ ] 4. Moves: the file format, the phases, the locked facing, the input, and the axe's overhead swing. `--check assets` finds a moveset, a move or a pose that doesn't exist, and phases or key poses that don't fit.
- [ ] 5. Hits: the sweep, one hit per swing, and `hp`. The overlay draws the swept area and the part that was hit. Tests: a fast swing can't skip a thin part, two swings in one tick both land, and the creatures' order doesn't matter.
- [ ] 6. Balance: `push`, the states, the flinch, the catching step and the stumble. Tests for each state, and that walking, turning, jumping and landing never leave `Controlled`.
- [ ] 7. Missed swings cost balance, by `own_push`. A test that the axe's miss recovers, and that a hit during a stumble makes a fall.
- [ ] 8. **The owner's check: does hitting the dummy feel right?** Tune the numbers with `--data` and the move's file. If it doesn't feel right, stop here and change the plan before building more.
- [ ] 9. The dummy that swings, and being hit by it.
- [ ] 10. Parries, by the rules above, with a parry for the axe. Tests: each rule failing alone, and the first and last working ticks and the ones just outside them.
- [ ] 11. Falls and get-ups. Tests: a body comes to rest on flat ground, on a step and after a ledge, never ends inside a tile, and always gets up. The same run twice gives the same digest.
- [ ] 12. A script for each outcome (a hit, a miss, a parry, a fall), played by the headless tests.
- [ ] 13. Checked by the owner in the running game: hits, misses, parries, falls and get-ups, facing both ways, and beside walls and ledges.
- [ ] 14. Update the feature docs, the specs, the map, the roadmap and CHANGELOG.md. The docs of steps 2 to 12 go in with each step; this is the last read through.

## Files

New:

- `docs/features/combat.md`, `docs/spec/combat.md`
- `game/crates/data/src/moves.rs`, `game/crates/data/src/poses.rs`
- `game/crates/sim/src/combat.rs`, `game/crates/sim/src/balance.rs`, `game/crates/sim/src/fall.rs`
- `game/assets/soulrend/movesets/`, `game/assets/soulrend/moves/`, `game/assets/soulrend/poses/`
- Scripts in `game/crates/game/tests/scripts/`

Changed:

- `game/crates/data/src/assets.rs`, `game/crates/data/src/check.rs`, `game/crates/data/src/params.rs`, `game/crates/data/src/items/weapons.rs`
- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`, `game/assets/test/items/iron_axe.ron`
- `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/movement.rs`, `game/crates/sim/src/player/actions.rs`
- `game/crates/sim/src/instance.rs`, `game/crates/sim/src/step.rs`, `game/crates/sim/src/digest.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/crates/render/src/player.rs`, `game/crates/render/src/overlay.rs`
- `game/crates/game/src/controls.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/input_state.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/headless.rs`

## Notes

- 2026-12-25: the owner asked how the other project's kinematics would work in 2D, chose rules for parries, and asked for this todo. The rest of the design is the agent's, and the owner hasn't settled it.
- 2026-12-25: parries by physical contact were considered. They need the weapons and arms simulated all the time, a much larger project. In a side view everything is also in one plane, so weapons would clash by accident all the time. And a player can learn a rule more easily than a simulation's result, which suits "the player can see why it happened" in [the vision](../vision.md#what-it-should-feel-like).
- 2026-12-25: what the other project learned. Legs that really carried the body ran at 0.8 m/s where 5 was wanted, so it moved to a balance model that drives the body. That works there. Its strikes and parries are planned but not built, so nothing here about combat has been proven by it.
- 2026-12-25: its model drives the pelvis by a limited force. Here the hitbox leads instead, because the player's walk reaches 7 blocks per second at once, and a force would make platforming feel slow to answer.
- 2026-12-25: left out, for later todos: enemies that decide, dodges and rolls, stamina costs, more moves and follow-ups, wounds to single limbs, learning an enemy's moves, bodies that aren't humanoid, and sound.
- 2026-12-25: a horizontal slash can't be told from a thrust in a side view, so strikes are overheads, thrusts, rising cuts and sweeps.
