# scale-and-movement

*Rationale only: the options considered and why. How the game works today is in the spec: [movement](../spec/movement.md), [world](../spec/world.md), [rendering](../spec/rendering.md), [combat](../spec/combat.md#moving-during-a-move).*

How big the player is beside the tiles, how fast they move, and how platforming and slow combat can be one game. Written 2026-12-26. The scale, the new walk and jump and the one-block steps are built. The ledge climb and the light swings aren't. What is settled is in the Scale, Player's size, Player's speed, Ledge climb, Grabbing, Player's swings and Stamina rows of [decisions](../decisions.md#decisions), and in the [decisions of the todo](../todo/general-scale-and-movement.md#decisions); the rest is still a proposal. The enemies this makes room for are in [giants](giants.md).

## The owner's direction

2026-12-26:

- Movement is fast and combat isn't. The combat should stay slow.
- Only slowing the movement would defeat the purpose of a map of tiles to platform around.
- One idea: smaller tiles and a slower walk, so that rough ground can be crossed without huge jumps.
- The player is small and nimble: slower than now, but still responsive.

## What is wrong now

The game has two modes, and each switches the other off:

- **Free, the player outruns the fight.** The iron axe's overhead takes 30 ticks to wind up. In that time a walk covers 3.5 blocks, and the axe reaches about 1.6 from the shoulder. Walking away answers almost anything.
- **In a move, the player can't platform.** A swing lasts 69 ticks. The walk is at 40% or less of its speed throughout, and no jump can start.

So the terrain matters until a fight begins, and then stops mattering. Slower movement alone narrows the gap but leaves both modes in place.

## Proposed: terrain is the defence

**The slowness belongs to the enemy, and the player answers it by moving.** A [giant](giants.md)'s attacks are slow, large and committed. The player reads one, and gets out of its way over, under or behind the terrain. Platforming is then how a fight is fought, not what happens between fights.

The smaller scale makes this possible, but doesn't do it alone: the split between the player and giants does.

## Scale

Shrinking the tiles, the player and the speeds together only moves the camera back. What changes the game is the ratios: the player's size in tiles, and speeds and jumps in body heights.

First values to try, not tuned:

| | Now | Proposed |
| --- | --- | --- |
| `TILE_SIZE` | 128 canvas pixels | 32 |
| The view | 15 x 8.4 tiles | 60 x 33.75 tiles |
| Player's hitbox | 1 x 2 tiles | 2 x 4 tiles |
| Player's height on the canvas | 256 pixels, 24% of it | 128 pixels, 12% of it |
| Walk | 7 tiles/s, 3.5 body heights/s | 9 tiles/s, 2.25 body heights/s |
| Time to walk across the view | 2.1 s | 6.7 s |
| Height of a jump | about 2.7 tiles, 1.4 body heights | 5 tiles, 1.25 body heights |
| Time in the air | 1 s | 0.75 s |
| Length of a jump | 7 tiles, 3.5 body heights | about 6.75 tiles, 1.7 body heights |

That jump needs a `gravity` of about 71 and a `jump_speed` of about -27.

**Why the view has to be wider:** an enemy four times the player's height is 8 blocks tall now, in a view of 8.4. At the proposed scale it takes up about half the view's height, with room to see an arm go up.

Considered:

- **64 pixels, and a player of 2 x 4 tiles.** The ground gets finer, but the player is as large on the canvas as now, so giants don't fit.
- **A camera that pulls back for giants.** The tiles could stay large, but the player's apparent size would change between fights, and the ratios that cause the problem would stay.
- **A player 3 tiles tall.** Leaves more room for giants, but at 96 pixels the limbs, and so the player's own poses, are harder to read.

**What it costs:**

- **The look.** The placeholder tiles are 32 x 32 textures, now drawn four times as large. At 32 pixels they are drawn at their own size, so the art is finer and less chunky. For large pixels, the final art could be 16 x 16, drawn twice as large.
- **The maps.** `terrain.size` is 100 x 50 tiles, which would be less than two views across. Scenes need more tiles, and the noise needs wider hills.
- **Everything measured in blocks:** the bodies, the poses, the weapons, the pushes and the test scenes.

## Moving over the ground

Each height of terrain asks for something different. This is what keeps the grid worth having at a lower speed:

| Height | What the player does |
| --- | --- |
| 1 tile | Walks up it, with no key pressed |
| 2 to 5 tiles | Jumps |
| 6 to 8 tiles | Jumps, catches the ledge with left Shift held and climbs, slowly and exposed |
| More | Finds another way |

Walking up one tile is needed, not a nicety: without it, finer ground means a jump every few steps. The body should rise over a few ticks, not snap. What goes up and down a step, and how the climb goes, is [settled](../todo/general-scale-and-movement.md#decisions). The ledge climb is part of this from the start (the Ledge climb and Grabbing rows in [decisions](../decisions.md#decisions)).

## Weight without delay

Slow and unresponsive are different things. A slow walk that starts at once feels heavy; one that starts late feels broken. The first two points are [settled](../todo/general-scale-and-movement.md#decisions).

- **The walk speeds up over about 6 ticks,** where it is instant today. A reversal takes about twice that.
- **The jump answers in the tick it is pressed.** A press just before landing, or just after leaving a ledge, should count too. Neither does today.
- **A turn answers at once,** and only the body takes time ([turning](turning.md)).

## The player's own attacks

If the player's swing stays at 69 ticks nearly rooted, the player isn't nimble, and the two modes remain. Proposed:

- **About 30 ticks for a light weapon's swing,** and longer for a heavy one. `weight_index` already does this.
- **More of the walk is kept,** around 60%, with less during the blow itself.
- **A swing can begin in a jump,** as now. It is how a high limb is reached.
- **A swing still commits.** Its owner can't turn, start a jump or cancel it, and keeps their flight in the air. This keeps "every move is a decision, and mashing is punished" ([vision](../vision.md#what-it-is)): the player is quick between decisions, not free of them.

The alternative is to keep the long swing for every weapon. Every hit is then a larger risk, but against a slow giant the player would be the clumsy one.

## What it would change

The **Player's size** row in [decisions](../decisions.md#decisions) has changed. **Moving during a move** stays, as no jump can start in one. `TILE_SIZE` is a constant that isn't free to change (rule 9 of [AGENTS.md](../../AGENTS.md)), so its new value is a decision too: the **Scale** row.

## How to test it

Before any giant exists: a rough test scene at the new scale, crossed back and forth. It works if crossing it is pleasant at the lower speed, and the route still matters.
