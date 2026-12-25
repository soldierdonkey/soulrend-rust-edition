# general-first-fight

Build the first fight: the player swings an axe at a dummy, and the dummy swings back and can be parried. Moves are authored as data; the weapon's path, the parry's rules and a balance number decide what comes of them. It follows the kinematics of the owner's other project, *a-tally-of-those-who-died*, cut down for 2D and for platforming.

- **Feature:** `general` (movement, kinematics, items, debug-tools, and a new feature, `combat`)
- **Added:** 2026-12-25
- **Progress:** 0/15 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** in the running game, the player hits a dummy with an overhead axe swing and it flinches, stumbles or falls by how hard it was hit; the player parries the dummy's own swing, or is hit by it; and the owner says it feels right.

## Decisions

Settled on 2026-12-25. Change them here if the plan changes. Step 1 moves them to [decisions](../decisions.md).

| Topic | Decision |
| --- | --- |
| Parries | Decided by rules, not by physical contact between weapons |
| Knockback | A push moves the hitbox, through the ordinary tile collision, so a hit can knock a creature off a ledge. Bodies still don't push each other |
| Falls | Our own small simulation in `sim`: a point at each joint, fixed lengths between them, gravity, and solid tiles that stop the points. No physics library |
| What a parry does | The strike does nothing, and the attacker takes a push away from the defender. Balance decides what comes of it. The push counts as the attacker's own swing, so by itself it makes a stumble at most, never a fall |
| Lines a parry covers | Each parry move lists them, so the weapon decides. A line it doesn't cover has to be jumped, ducked or stepped away from. Later, the player picks between several parry moves; a moveset's `parries` is a list from the start, and this todo uses its first |
| Moving during a move | A move's `walk` says how much of the walk speed is left in each phase. No jump can start until the move ends. A move begun in the air keeps its flight |
| Weight | The sum of the weights of a body's parts, from its files. `TorsoRegistryData` gets a `weight` |
| Getting up | A fallen body leads and the hitbox follows. It stays down until there is room to stand, and crawls to find it: the player by holding A or D, and a creature with no input towards the nearest room |
| Hits on a fallen creature | They take `hp` and push the body, and its wait to get up starts again |
| Weapon in hand | The item in the hotbar slot picked with the keys 1 to 9. A new player has `test:iron_axe` in the first, no longer in an armour slot. Play shows the nine slots along the bottom of the screen, with the picked one marked |
| Duck | A pose while S is held. It lowers the body, not the hitbox, and the walk is slowed to a fraction in the params file |
| Pushed into a wall | At or above a set speed, a field in the params file, the creature falls, whatever pushed it. Below it, the push ends there |
| Buttons | The left mouse button strikes and the right one parries. Each is a press in `Actions` |
| At 0 `hp` | The dummy falls, and gets up with full `hp`. The player's `hp` stops at 1. Death is left for the roguelite loop |
| The swinging dummy | Starts a swing every 120 ticks, a constant beside its test scene |

## Design

This is the agent's proposal, apart from the decisions above. Names are proposals too.

### What stays

The hitbox stays in charge of where a creature is: walking, jumping and tile collision don't change, and a pose never moves or resizes it. A [push](#balance) moves it, and in a [fall](#falls) it follows the body. Physics never drives a creature on its feet. The [walk](../spec/kinematics.md#the-walk) and `solve_limb` are used as they are.

### Poses

A pose sets, for a creature facing right: how far the hips are lowered, how far the torso leans about them, where each hand is from its shoulder, the held weapon's angle, and, if it says so, where the feet are. Facing left mirrors it. A part that a pose leaves out does what it does today, so the legs go on walking.

- The shoulders and the head turn with the lean, and go down with the hips. The feet don't, so the knees bend.
- A pose is blended from the last one by the ends of the limbs, never by their angles, as [between two ticks](../spec/kinematics.md#between-two-ticks) already does. The lean and the weapon's angle go the short way round.
- Holding S (`Actions::vertical` at `Down`) on the ground ducks: a pose with the hips lowered, so a high swing passes over. It walks at a fraction of its speed, a field in the params file. A move's poses take its place. Tiles still see the whole hitbox, so it doesn't fit under a lower roof.
- The weapon is `ArmPair::weapon`, which nothing draws yet. It is the item in the picked hotbar slot, if that is a weapon; with none, there is nothing to swing. Picking another slot during a move is dropped, as any press is. A hand holding it is `Controlled`.

### Moves

A move is a RON file with:

| Field | What it is |
| --- | --- |
| `startup`, `active`, `recovery` | Phases, in ticks |
| `poses` | Key poses, each at a tick |
| `walk` | How much of the walk speed is left in each phase, such as `(0.4, 0.0, 0.3)` |
| `line` | `High`, `Mid` or `Low`: where a strike comes in |
| `damage`, `push` | What a hit does, before the weapon's weight. A parry's `push` is what the attacker takes |
| `own_push` | What the swing does to its owner's balance if it hits nothing |
| `reach` | How far a step can catch the owner during each phase, as a fraction |
| `parry` | For a parry only: the ticks in which it works, and the `lines` it covers, such as `[High, Mid]` |

- Facing is locked from the first tick to the last, so the body never flips in mid-swing.
- A creature slows to a phase's `walk` speed by `friction`, not at once, so a swing out of a run carries on a little. It can't jump until the move ends.
- A move can't be cancelled. A press during one is dropped.
- A stumble or a fall ends it.
- `weight_index` scales the phases and `push`: a heavier weapon is slower and hits harder.
- The axe's moves are named by its `moveset`. `test:iron_axe` already names `soulrend:movesets/axe`, but no such file exists. A moveset lists its strikes and its `parries`; for now the first of each is used. `MovesetRegistryData`, `WeaponMoveset`, `WeaponMove` and `WeaponMoveData` are unused; the new types replace them.

### Hits

In the active phase, the weapon's edge sweeps an area between where it was last tick and where it is now. A creature is hit if the area meets one of its posed parts, and the part met first is the one hit. So ducking or leaning out of the way works because the body isn't there.

- A swing hits each creature at most once.
- Tiles don't stop a weapon.
- Every creature moves first, then all hits are found, then all are applied. So two swings can land in the same tick, and the order of the creatures never matters.
- A hit takes `hp`, and adds to the target's push. The player's `hp` stops at 1. A dummy at 0 falls, and has full `hp` when it gets up.

### Parries

For each strike that would hit, the rules are checked in this order. It is parried if all hold, and is an ordinary hit if any doesn't:

1. The defender is in its parry's working ticks.
2. The defender faces the attacker.
3. The parry covers the strike's `line`.

The weapons don't have to touch. The state dump says which rule failed, so a missed parry can be explained.

A parried strike does no damage and is spent. The attacker takes the parry's `push`, away from the defender, and [balance](#balance) decides: it flinches or steps and its move goes on into recovery, or it stumbles and its move ends. The push counts as from its own swing, so a parry alone never makes it fall, except into a wall, but a hit while it stumbles does.

### Balance

In a side view, balance is one number per creature. It counts what hits and swings add, and never walking or jumping, so moving about costs nothing.

- **`push`**, in blocks per second, positive to the right, is what hits and swings have added: the `push` of a hit or a parry, divided by the weight of the creature that takes it. It dies away over time. It is kept apart from the walk's velocity, which a held key sets at once, and the hitbox moves by the two together.
- **How far it carries the creature** is `push / ω`, with `ω = √(gravity / h)` and `h` the height of the hips. With today's gravity of 22 and `h` near 1 block, `ω` is about 4.7 per second, so a push of 2 carries it about 0.4 blocks.
- **The state** follows from that distance:

| Distance | State | What happens |
| --- | --- | --- |
| Within the feet | `Controlled` | The torso and arms flinch, and the move goes on |
| Within a step | `Perturbed` | One foot steps to catch it, and the move goes on |
| Beyond a step, from its own swing or from being parried | `Stumbling` | The move ends. It steps until it has caught itself, and can't act |
| Beyond a step, from anything else | `Falling` | It falls |

- Each boundary has two thresholds, one to enter and one to leave, so a state doesn't flicker.
- A hit during a stumble is read as "anything else", so a missed heavy swing is a real opening.
- A wall stops a push. If the push was at or above a set speed the creature falls, even one that was only parried; if not, the push ends there.
- In the air there are no feet to stand on: a hit only adds push, and the state is read on landing.

### Falls

`Falling` lets go of the pose until the body lies still, then a get-up pose brings it back. The hitbox follows the body, and doesn't collide with tiles while it does. Getting up needs a place for the whole hitbox where the body lies; without one, the creature stays down and crawls until it has one: the player towards the held A or D, and a creature with no input towards the nearest place it can stand. A hit on a fallen creature takes `hp`, pushes the body, and starts its wait to get up again. In between, the body is a point at each joint, with fixed lengths between the points, gravity, and limits that keep knees and elbows from bending the wrong way. Solid tiles stop the points, and limbs pass through each other. The points start with the creature's velocity, and the part that was hit gets the hit's push. They are plain data in the creature, so `Instance`'s comparison, the digest and replays cover them. Until step 12, `Falling` is a long stumble, so everything before it can be judged first.

### The dummy

A second creature with the player's body and no mind. In one test scene it stands. In another it starts the same swing every 120 ticks, so parries can be practised and tested. `Instance` holds one player today; it gets a list of creatures, in a fixed order, which the digest and the overlay cover too.

## Steps

Each step ends with `./scripts/check.sh` and the headless command for its kind of change ([AGENTS.md](../../AGENTS.md#rules), rule 7).

- [ ] 1. Docs first: rows in `docs/decisions.md`, `docs/features/combat.md` and `docs/spec/combat.md`, with what isn't built marked **(planned)**, and `combat` in the feature index and the map. Add move, pose, parry and push to the terms.
- [ ] 2. Poses: the type, its registry, blending, mirroring, the lean, the lowered hips, the drawn weapon, and the duck. Look at pictures of one pose facing each way, and of a duck. With no pose set and nothing in hand, every picture is the same to the byte as before.
- [ ] 3. The weapon in hand: picking a hotbar slot with 1 to 9, the new player's axe in the first, and the hotbar in play. Look at a picture with each of two slots picked.
- [ ] 4. More than one creature in an `Instance`, covered by the digest, the state dump, drawing and the overlay. A test scene with a standing dummy.
- [ ] 5. Moves: the file format, the phases, the locked facing, the slowed walk, the input, and the axe's overhead swing. `--check assets` finds a moveset, a move or a pose that doesn't exist, and phases or key poses that don't fit.
- [ ] 6. Hits: the sweep, one hit per swing, and `hp`. The overlay draws the swept area and the part that was hit. Tests: a fast swing can't skip a thin part, a high thrust, made in the test, misses a duck, two swings in one tick both land, and the creatures' order doesn't matter.
- [ ] 7. Balance: `push`, moving the hitbox by it, the states, the flinch, the catching step and the stumble. Tests for each state, that a push carries a creature off a ledge, that a wall stops a slow one and a fast one makes a fall, and that walking, turning, jumping and landing never leave `Controlled`.
- [ ] 8. Missed swings cost balance, by `own_push`. A test that the axe's miss recovers, and that a hit during a stumble makes a fall.
- [ ] 9. **The owner's check: does hitting the dummy feel right?** Tune the numbers with `--data` and the move's file. If it doesn't feel right, stop here and change the plan before building more.
- [ ] 10. The dummy that swings, and being hit by it.
- [ ] 11. Parries, by the rules above, with a parry for the axe. Tests: the same parry makes a light attacker stumble and a heavy one only step, each rule failing alone, and the first and last working ticks and the ones just outside them.
- [ ] 12. Falls and get-ups. Tests: a body comes to rest on flat ground, on a step and after a ledge, never ends inside a tile, and gets up, after a crawl if it lies in a gap one block high. A hit on a fallen body delays its getting up. The same run twice gives the same digest.
- [ ] 13. A script for each outcome (a hit, a miss, a parry, a fall), played by the headless tests.
- [ ] 14. Checked by the owner in the running game: hits, misses, parries, falls and get-ups, facing both ways, and beside walls and ledges.
- [ ] 15. Update the feature docs, the specs, the map, the roadmap and CHANGELOG.md. The docs of steps 2 to 13 go in with each step; this is the last read through.

## Files

New:

- `docs/features/combat.md`, `docs/spec/combat.md`
- `game/crates/data/src/moves.rs`, `game/crates/data/src/poses.rs`
- `game/crates/sim/src/combat.rs`, `game/crates/sim/src/balance.rs`, `game/crates/sim/src/fall.rs`
- `game/assets/soulrend/movesets/`, `game/assets/soulrend/moves/`, `game/assets/soulrend/poses/`
- Scripts in `game/crates/game/tests/scripts/`

Changed:

- `game/crates/data/src/kinematics.rs`, `game/crates/data/src/key.rs`, `game/assets/soulrend/torso/test.ron`, `game/crates/sim/src/player/inventory.rs`
- `game/crates/data/src/assets.rs`, `game/crates/data/src/check.rs`, `game/crates/data/src/params.rs`, `game/crates/data/src/items/weapons.rs`
- `game/assets/config/params.ron`, `game/crates/data/test_values/params.ron`, `game/assets/test/items/iron_axe.ron`
- `game/crates/sim/src/kinematics.rs`, `game/crates/sim/src/creature.rs`, `game/crates/sim/src/movement.rs`, `game/crates/sim/src/player/actions.rs`
- `game/crates/sim/src/instance.rs`, `game/crates/sim/src/step.rs`, `game/crates/sim/src/digest.rs`, `game/crates/sim/src/test_scenes.rs`
- `game/crates/game/src/frame.rs`, `docs/spec/items.md`, `docs/spec/menus.md`
- `game/crates/render/src/player.rs`, `game/crates/render/src/overlay.rs`
- `game/crates/game/src/controls.rs`, `game/crates/game/src/runtime.rs`, `game/crates/game/src/input_state.rs`, `game/crates/game/src/in_game.rs`, `game/crates/game/src/headless.rs`

## Notes

- 2026-12-25: the owner asked how the other project's kinematics would work in 2D, chose rules for parries, and asked for this todo. The rest of the design was the agent's. The owner settled its open questions the same day, in [Decisions](#decisions).
- 2026-12-25: parries by physical contact were considered. They need the weapons and arms simulated all the time, a much larger project. In a side view everything is also in one plane, so weapons would clash by accident all the time. And a player can learn a rule more easily than a simulation's result, which suits "the player can see why it happened" in [the vision](../vision.md#what-it-should-feel-like).
- 2026-12-25: what the other project learned. Legs that really carried the body ran at 0.8 m/s where 5 was wanted, so it moved to a balance model that drives the body. That works there. Its strikes and parries are planned but not built, so nothing here about combat has been proven by it.
- 2026-12-25: its model drives the pelvis by a limited force. Here the hitbox leads instead, because the player's walk reaches 7 blocks per second at once, and a force would make platforming feel slow to answer.
- 2026-12-25: left out, for later todos: picking between several parry moves, enemies that decide, dodges and rolls, stamina costs, more moves and follow-ups, wounds to single limbs, learning an enemy's moves, bodies that aren't humanoid, a hitbox that shrinks in a duck, and sound.
- 2026-12-25: a horizontal slash can't be told from a thrust in a side view, so strikes are overheads, thrusts, rising cuts and sweeps.
- 2026-12-25: knockback (was Q3). Considered moving the hitbox, only posing the body, and moving it only in stumbles and falls. The owner chose moving it: what is seen then matches the balance rule, and ledges and walls matter in a fight.
- 2026-12-25: falls (was Q2). Considered our own small simulation, `rapier2d` and authored falls. The owner chose our own: its state is plain data, which replays and the digest need, and authored falls look wrong on the ledges and walls that knockback sends bodies to.
- 2026-12-25: what a parry does (was Q1). Considered a fixed stumble, a push that balance decides, and only stopping the strike. The agent recommended the fixed stumble, for a reward that is always the same. The owner chose the push: heavy attackers resist it with no special case.
- 2026-12-25: the lines a parry covers. Considered the weapon deciding, aiming with the mouse, and every parry covering every line. The owner chose the weapon, and wants the player to pick between several parry moves eventually. So strikes have to be told apart from the start, and the file format has room for more parries.
- 2026-12-25: moving during a move (was Q4). Considered a slowed walk set for each phase, standing still, and moving freely. The owner chose the slowed walk: swings stay a commitment without a dead stop, and a move can still root its owner with zeros.
