# giants

*Rationale only: the options considered and why. How creatures work today is in the spec: [combat](../spec/combat.md), [kinematics](../spec/kinematics.md), [movement](../spec/movement.md).*

Large, clumsy enemies that are fought a limb at a time by a small, quick player. Written 2026-12-26. **Nothing here is built.** What is settled is in the rows of [decisions](../decisions.md#decisions) from Kinds of enemy to Turning; the rest is still a proposal. The scale that makes room for giants is in [scale-and-movement](scale-and-movement.md), and how they turn is in [turning](turning.md).

A **giant** here is an enemy several times the player's height, whose torso leads its body.

## The owner's direction

2026-12-26:

- Enemies are huge and clumsy, like Skeletron or the Moon Lord in Terraria. The player is small and nimble.
- Today's combat suits two rigid, structured characters. Split them into two classes.
- **The player** may or may not have a skeleton, but the body is small and responsive either way, and driven by movement much as now.
- **Enemies** have large, sluggish, unresponsive skeletal bodies, likely a full ragdoll driven by the torso.
- The player targets one limb at a time, not one full bar.

## Two kinds of body

The line between them is **what leads**, not who has a skeleton:

| | The player | A giant |
| --- | --- | --- |
| What leads | The hitbox | The torso |
| The limbs | Posed to match, at once | Chase their poses, late and heavily |
| What can be hit | One body, one `hp` | Each limb, with its own health |
| What slows it | Its own swings | Its own weight, always |
| What a mistake costs | A stumble or a fall | A limb left within reach |

[The hitbox leads](../spec/combat.md#the-hitbox-leads) for every creature today, because a force would make platforming slow to answer. Giants don't platform, so the reason doesn't apply to them. The rest is shared: the tick, moves as data, key poses, lines and parries.

## The torso is driven, and the limbs lag

**Not a full ragdoll** (the Giant's body row in [decisions](../decisions.md#decisions))**.** The enemy's mind moves the torso along a path. Each limb is pulled towards an authored pose with limited strength, so it starts late, swings past and settles. That lag is the clumsiness.

- **Legs don't hold the giant up.** They step to follow the torso, and look as if they do.
- **Attacks are authored:** the poses, and the `startup`, `active` and `recovery` ticks. The strength of a limb has to be enough to arrive on time.
- **A limb hurts only in the `active` ticks** of a move. One that swings loose does nothing, so every hit had a warning.
- **A limb goes limp when it breaks,** and the whole body when it dies. Only then is it a true ragdoll.

The points at each joint that [falls](../spec/combat.md#falls) already simulate are a start for this, with no physics library.

Considered:

- **A full ragdoll that stands and walks by its own strength.** The owner's other project, *A Tally of Those Who Died*, tried legs that carry the body. After five tries, running reached 0.8 m/s of the 5.0 wanted, and it changed to a driven root. It would also make the timing of attacks hard to predict, and this game needs them read.
- **Fully posed limbs, with no simulation.** The simplest, and exact. But a hit wouldn't move the arm it lands on, and heaviness would have to be drawn by hand into every pose.

## The loop of a fight

1. **Read.** An arm goes up, slowly.
2. **Avoid.** The player uses the ground: off a ledge, behind a rise, under the arm.
3. **Strike.** The arm is stuck where it landed. It is low, still and within reach.
4. **Break.** Enough of that, and the giant loses the limb.

**The giant's recovery is the opening.** A small player can't reach a shoulder from the ground, so either the giant brings a limb down, or the player climbs to it, on the terrain or on the giant itself (the Climbing a giant and Limits of a climb rows in [decisions](../decisions.md#decisions)). Different ground makes the same giant a different fight.

### How long a warning has to be

At least the time to react, and the time to get clear:

> `startup` ≥ reaction + distance to safety ÷ walk speed

For a slam 6 tiles wide, a player 2 tiles wide in its middle has 4 tiles to go. At 9 tiles/s that is 27 ticks, and about 18 more to react: 45 at least. Most attacks should take 60 to 90, and a quick one near 45 is a hard attack. If a giant's reach or the walk speed changes, this has to be worked out again.

## Limbs

- **Each limb has its own health.** It is chosen by where the weapon goes, not by a lock-on.
- **There is no full bar.** Damage shows on the limb itself, by cracks (the Showing a limb's damage row in [decisions](../decisions.md#decisions)). A small bar beside a limb that was just hit could help, if cracks aren't clear enough.
- **Breaking one changes the fight:**

  | Broken | What follows |
  | --- | --- |
  | An arm | Its attacks are gone. It hangs limp |
  | A leg | The giant drops to its knees, slower, with its head in reach |
  | The head or the core | It dies |

- **Not every limb has to be broken.** The head or core kills, but is out of reach or covered at first. Breaking limbs is how the player gets to it, and which ones is their choice.
- **The giant adapts.** With fewer limbs, a fight would get easier as it is won. So what is left gains attacks: a giant with one arm sweeps wider, and one on its knees lunges.
- **A parry turns away the limb,** not the giant. The [rules](../spec/combat.md#parries) can stay, with the limb's weight in place of the creature's. A parried arm is thrown wide and is open for longer. Some blows should be too heavy to parry.

Considered: **every limb must be broken**, as with the Moon Lord's eyes. It is clear, but makes every fight the same length and takes the choice away. It could suit one boss.

## Giants and the terrain

Tiles can't be destroyed, so a giant has to fit in the world:

- **Its torso isn't stopped by small steps.** A wide box that collides as the player's does would catch on every tile. The torso keeps a height above the ground beneath it, and the feet find their own places.
- **Its arms pass through tiles,** except while they could hit a player (the Giants and tiles row in [decisions](../decisions.md#decisions)). If they collided everywhere they would snag, and look broken more than clumsy.
- **So a roof is cover.** An attack stops at the first solid tile, which makes the terrain a defence. That is the point. The other choice was that a player under a roof is still hit, and that this is shown plainly.
- **It can't be led into a hole or stuck behind a wall.** The arena has to be made for it, or it has to climb.

## Fewer, larger encounters

A giant takes a view of its own and several minutes. If every enemy is one, every fight is a boss fight, and there is nothing to learn the controls on or to fill the road between. So some enemies are the player's size and use the player's kind of body (the Kinds of enemy row in [decisions](../decisions.md#decisions)). That also keeps a use for the duel that the first fight built.

## What it would change

These rows in [decisions](../decisions.md#decisions), for giants only: **Knockback**, **Pushed into a wall**, **Falls**, **Getting up**, **Creature weight**, **Parried strikes**, **Length of a stumble** and **Cause of a stumble**. The **Physics** row changes too, as a torso would no longer be a box stopped by tiles. The **Parries** row, decided by rules, stays.

## How to test it

1. **One arm, with no giant.** It hangs from a fixed point, slams, sticks, and can be broken. If that isn't fun, a whole giant won't be.
2. **The same arm over uneven ground,** to see whether the terrain is a defence.
3. **A torso with two arms and a head,** which floats. No legs yet.
4. **Legs,** and a giant that walks and [turns](turning.md).
