# turning

*Rationale only: the options considered and why. How a turn works today is in the spec: [kinematics](../spec/kinematics.md#facing).*

How a creature goes from facing left to facing right without snapping. Written 2026-12-26. **Nothing here is built.** The two facings are settled, in the Turning row of [decisions](../decisions.md#decisions); so is how the player's body turns, in [general-player-body](../todo/general-player-body.md#decisions). How a giant's does is still a proposal. The two kinds of body are in [giants](giants.md#two-kinds-of-body).

## The owner's direction

2026-12-26:

- No snapping between left and right, as there is now.
- The sprites are mirrored, and the pose moves to the other side slowly, through motors.
- The rule for the player is slightly different.

## What is wrong now

A turn takes one tick. The body, the held weapon, the knees and the elbows all swap sides at once. On a small, fast body it looks abrupt, and on a giant it would remove all sense of weight.

## Two facings

Keep apart the way the creature **acts** and the way it **looks**:

| | The way it acts | The way it looks |
| --- | --- | --- |
| **The player** | Turns in the tick the key is pressed | Catches up in about 6 to 8 ticks |
| **A giant** | Turns when its body has | About 60 to 90 ticks |

For the player, the turn is only drawn. For a giant, it is something it does, and an opening. That is the difference between the two rules.

## How the body turns

In a side view, a body that turns goes through facing the viewer. So each part's distance forward from the body's middle shrinks to nothing, then grows on the other side.

- **Each part turns on its own,** from 1 (facing one way) through 0 to -1 (the other). That number multiplies how far forward the part and its joints are.
- **A sprite is mirrored as its part passes 0,** where the change shows least.
- **The parts go in order:** head, torso, arms, then the weapon. The head shows where the body is going, and the weapon drags behind.
- **Knees and elbows need no rule of their own.** Their bend shrinks to nothing and opens on the other side, as if the knee pointed at the viewer halfway. They don't pop, and the limb needn't straighten, which a standing leg couldn't do without lifting the hips.
- **A giant's limbs chase the turning pose** as they chase any other, so they arrive after it.

Considered:

- **The whole picture squashed and mirrored at once.** Very simple, but it looks like a sheet of paper turning over. It is a fair first test for the player, where it is over in 8 ticks.
- **Only the pose moves, and the sprites are mirrored in one tick.** Cheaper, and fine for parts that look the same both ways. A head or an axe would still flip visibly.
- **Drawings of the body from the front.** The best look, but needs art for every part and every piece of equipment.

## The player

- **Walking and striking go the new way at once.** With a short [change of speed](scale-and-movement.md#weight-without-delay), the feet and the body turn together.
- **No turn during a move,** as now. It is part of the commitment.
- **A blow has to be seen from where it comes.** Hits follow the drawn weapon, so a strike pressed during a turn has to finish the turn before `active`. So the visible turn can't be longer than the shortest `startup`.
- **A second turn during the first** goes back from where the body is, and doesn't start again.

## Giants

- **A turn is like a move:** it has a warning, it takes time, and the giant doesn't begin another attack until it is over.
- **Getting behind one is a reward.** The giant waits a moment before it turns, so the player has that time as well.
- **Behind isn't safe for long.** Each giant needs an answer for it, such as a kick back or a stomp. Otherwise every fight is won by circling.
- **It can be hit all through the turn,** each limb where it is drawn.

At 9 tiles/s, a player 2 tiles wide gets past a giant 8 tiles wide in about 67 ticks. A turn much shorter than that is never worth running for, and one much longer makes the back too safe.

### Giants that face the viewer

Skeletron and the Moon Lord hardly have this problem, since they face the screen. The owner said that some giants may be more or less symmetric. Such a giant has a left arm and a right arm, not a front and a back. It leans and looks towards the player, and never turns.

This suits giants that float or stay in one place, and is the cheaper kind to build first. Only a giant that walks needs the turn above.

## How to test it

The player first, with an axe in hand, turning back and forth at a walk and in the air. It works if the turn can be seen, and the controls don't feel any later than now. A giant's turn waits for [a giant that walks](giants.md#how-to-test-it).
