# Decisions

Settled design decisions, one row each, and the open questions still to settle. To settle them, run `/resolve docs/decisions.md`.

## Decisions

Collected on 2026-12-22 from the old readme and the code, except where a row says otherwise. Change them here if the plan changes, and update the docs they point to.

A row says only what was chosen, and links the spec section. The details go in the spec, and a change updates the row and the spec in the same commit.

| Topic | Decision |
| --- | --- |
| Genre | A 2D side-view roguelite soulslike RPG ([vision](vision.md)) |
| Multiplayer | None |
| Engine | Rust, drawing with wgpu (2026-12-22) ([rendering](spec/rendering.md#the-graphics-device)) |
| Workspace | Four crates, `data`, `sim`, `render` and `game`; `data` and `sim` never depend on the graphics or window libraries (2026-12-22) ([architecture](spec/architecture.md#crate-graph)) |
| Units | One block is 1.0; y grows downward ([movement](spec/movement.md#model)) |
| Canvas | A fixed 1920x1080 canvas scaled to the window with black bars ([rendering](spec/rendering.md#the-canvas)) |
| Camera | Centred on any given point, not necessarily the player, and clamped to the map ([rendering](spec/rendering.md#the-camera)) |
| Physics | Kinematic axis-aligned boxes against solid tiles. Entities don't push entities ([movement](spec/movement.md#collision)). A hit's push and a fallen body are the Knockback and Falls rows |
| Fluids | Planned, and completely static |
| World | Installation > instance > world (dimension) > scene > tiles; one scene loaded at once; tiles can't be destroyed ([world](spec/world.md#model)) |
| Generation | Noise for now; a structure-based system later ([world](spec/world.md#generation)) |
| Content | Data files under `game/assets/`, embedded in the binary, keyed `namespace:path` ([data](spec/data.md#keys)) |
| Content format | RON. New files are RON, and an old JSON file is converted when it is next edited (2026-12-22) ([data](spec/data.md#from-json-to-ron)) |
| Inventory | 9 hotbar slots, 18 inventory slots, 4 armour slots and the mouse slot ([items](spec/items.md#the-inventory)) |
| Menus | Every menu is a screen in a data file. Screens are a stack, in play and outside it: opening one puts it on top, and going back shows the one below (2026-12-25) ([menus](spec/menus.md#the-stack)) |
| Screens over play | E opens the inventory. The world keeps running, the keys for the player are ignored, and Escape closes the screen before it leaves the instance (2026-12-24) ([menus](spec/menus.md#a-screen-over-play)) |
| Tick | The simulation steps at a fixed 60 Hz (2026-12-22) ([main-loop](spec/main-loop.md#the-tick)) |
| Frame time | A target for the slowest 1% of frames and for the game's own work, measured only when the owner agrees to the run (2026-12-24) ([debug-tools](spec/debug-tools.md#the-target)) |
| 2D drawing | Our own small 2D layer in `render`, on wgpu (2026-12-22) ([rendering](spec/rendering.md#the-2d-layer)) |
| Window and input | winit (2026-12-22) ([main-loop](spec/main-loop.md#window-and-input)) |
| Text | fontdue makes the letters, and our 2D layer draws them (2026-12-22) ([rendering](spec/rendering.md#the-font)) |
| Graphics backends | Metal on macOS, Vulkan, and DirectX 12 on Windows (2026-12-23) ([rendering](spec/rendering.md#the-graphics-device)) |
| Window resolution | The display's physical pixels (2026-12-23) ([main-loop](spec/main-loop.md#window-and-input)) |
| Window colours on macOS | Not converted to sRGB, so as vivid as before wgpu (2026-12-23) ([rendering](spec/rendering.md#the-window)) |
| Rewrite order | The wgpu rewrite comes after the kinematics asset files, once creating an instance works, and before limbs are solved or drawn (2026-12-22) ([roadmap](roadmap.md)) |
| Headless frame | Drawn by wgpu to an offscreen texture, with no window (2026-12-22) ([headless-render](spec/headless-render.md#the-frame)) |
| Headless formats | Replays, scripts and state dumps are RON (2026-12-22) ([headless-render](spec/headless-render.md#formats)) |
| Kinematics format | A body, torso, head (optional), leg set, arm pair, limb, segment and joint are each their own file, linked by key (2026-12-22) ([kinematics](spec/kinematics.md#the-files)) |
| Body sizes | In blocks (2026-12-22) ([kinematics](spec/kinematics.md#the-files)) |
| Held weapon | Set on the creature, not in its body's files (2026-12-22) ([kinematics](spec/kinematics.md#the-files)) |
| Scale | A tile is 32 canvas pixels, so the view is 60 x 33.75 tiles (2026-12-26) ([rendering](spec/rendering.md#the-canvas)) |
| Player's size | A hitbox 2 blocks wide and 4 tall (2026-12-26, was 1 x 2 from 2026-12-23) ([kinematics](spec/kinematics.md#the-files)) |
| Player's speed | A walk of 9 blocks/s and a jump 5 blocks high, as first values to tune, and one-block steps walked up with no key (2026-12-26) ([movement](spec/movement.md#a-step)) |
| One-block steps | Every creature on the ground goes up and down them by itself, however it moves: in a walk, in a move and when pushed. A rise of two blocks or more is a wall, and a drop of two or more takes it into the air (2026-12-26) ([movement](spec/movement.md#one-block-steps)) |
| Change of speed | A free walk takes about 6 ticks to full speed and 12 to turn round, on the ground and in the air, with a number for each (2026-12-26) ([movement](spec/movement.md#a-step)) |
| Forgiven jump press | A press counts up to 6 ticks before landing and up to 6 ticks after leaving a ledge (2026-12-26) ([movement](spec/movement.md#a-jump)) |
| Map size | 400 x 100 tiles, about seven views across and three high, with hills that mostly go up a block at a time (2026-12-26) ([world](spec/world.md#a-new-instance)) |
| Ledge climb | Part of the new movement from the start: the player catches a ledge 6 to 8 blocks up and climbs it, slowly and exposed. They hang while left Shift is held, a press of W climbs, and with the direction away from the wall it jumps off. A hit with a light push only shakes them, and a heavier one throws them off (2026-12-26, light hits 2026-12-28) ([movement](spec/movement.md#a-ledge)) |
| Grabbing | The player holds left Shift to catch a ledge or to hold on to a giant. Standing on top needs no key. Built for ledges, not for giants yet (2026-12-26) ([movement](spec/movement.md#a-ledge), [scale-and-movement](notes/scale-and-movement.md#moving-over-the-ground)) |
| Parries | Decided by rules, not by weapons touching (2026-12-25) ([combat](spec/combat.md#parries)) |
| Parried strikes | The strike does nothing, and pushes the attacker away from the defender. It counts as the attacker's own swing: by itself it makes a stumble at most, never a fall (2026-12-25) ([combat](spec/combat.md#parries)) |
| Parry lines | Each parry move lists the lines it covers, so the weapon decides. A moveset has a list of parries, for the player to pick between later (2026-12-25) ([combat](spec/combat.md#parries)) |
| Knockback | A push moves the hitbox, through the ordinary tile collision, so a hit can knock a creature off a ledge. Bodies still don't push each other (2026-12-25) ([combat](spec/combat.md#push)) |
| Pushed into a wall | At or above a set speed the creature falls, whatever pushed it. Below it, the push ends there (2026-12-25) ([combat](spec/combat.md#push)) |
| Falls | Our own small simulation in `sim`, of a point at each joint. No physics library (2026-12-25) ([combat](spec/combat.md#falls)) |
| Getting up | A fallen body leads and the hitbox follows. It stays down until there is room to stand, and crawls to find it (2026-12-25) ([combat](spec/combat.md#getting-up)) |
| Hits on a fallen creature | They take `hp` and push the body, and its wait to get up starts again. That holds for quick weapons too for now, though a sword can keep a creature down (2026-12-26) ([combat](spec/combat.md#getting-up)) |
| Creature weight | The sum of the weights of its body's parts, from their files (2026-12-25) ([combat](spec/combat.md#push)) |
| Moving during a move | A move says how much of the walk speed is left in each phase. No jump starts until it ends, and one begun in the air keeps its flight (2026-12-25) ([combat](spec/combat.md#moving-during-a-move)) |
| Flight during a move | In the air during a move, A and D do nothing: the horizontal speed stays as it was until the creature lands or the move ends, and `friction` doesn't slow it (2026-12-25) ([combat](spec/combat.md#moving-during-a-move)) |
| Player's swings | Short and mobile for a light weapon: about 30 ticks at around 60% of the walk, less in the blow, as first values to tune. A heavy weapon is slower. Still no turn, new jump or cancel (2026-12-26) ([combat](spec/combat.md#moving-during-a-move)) |
| Light weapon | An iron sword with moves of its own. The iron axe stays the heavy weapon, and the dummy keeps it (2026-12-26) ([combat](spec/combat.md#moving-during-a-move)) |
| Stamina | Swings, parries and holding on to a giant cost it, and a strike made while holding on costs extra. Jumps are free. A swing or parry works if any stamina is left, and takes it to 0 at the least. Every creature with the player's kind of body has it, and it comes back quickly after a pause. Built but for giants (2026-12-26) ([combat](spec/combat.md#stamina)) |
| Length of a stumble | Until the creature has caught itself, and at least until the move it ended would have been over. One that a parry causes also lasts at least as long as the parry's file says (2026-12-25) ([combat](spec/combat.md#the-states), [parries](spec/combat.md#parries)) |
| Cause of a stumble | A creature's own missed swing, or being parried. A hit alone makes a flinch, a step or a fall (2026-12-25) ([combat](spec/combat.md#the-states)) |
| A hit soon after a miss | A hit counts at least as much as it would alone, so the push of a creature's own miss never softens it (2026-12-25) ([combat](spec/combat.md#the-states)) |
| Fight buttons | The left mouse button strikes and the right one parries (2026-12-25) ([combat](spec/combat.md#moves)) |
| At 0 `hp` | The dummy falls, and gets up with full `hp`. The player's `hp` stops at 1, until the roguelite loop brings death (2026-12-25) ([combat](spec/combat.md#hits)) |
| Swinging dummy | It starts a swing every 120 ticks, a constant beside its test scenes, and turns to face the player as it starts each one (2026-12-25) ([combat](spec/combat.md#the-dummy)) |
| Weapon in hand | The item in the hotbar slot picked with 1 to 9. A new player has `test:iron_axe` in the first and `test:iron_sword` in the second. Play shows the nine slots, with the picked one marked, but not under an open screen (2026-12-25) ([items](spec/items.md#the-weapon-in-hand)) |
| Duck | A pose while S is held. It lowers the body, not the hitbox, far enough that a thrust at head height passes over, and slows the walk (2026-12-25) ([kinematics](spec/kinematics.md#the-duck)) |
| Kinds of enemy | A mix: giants, and enemies the player's size with the player's kind of body. Not built yet (2026-12-26) ([giants](notes/giants.md#fewer-larger-encounters)) |
| Giant's body | The torso is driven, and each limb is pulled towards authored poses with limited strength, so it lags. Only a broken limb or a dead body is limp. Not built yet (2026-12-26) ([giants](notes/giants.md#the-torso-is-driven-and-the-limbs-lag)) |
| Killing a giant | Its head or core kills it, and is out of reach or covered at first. Breaking limbs, each with its own health, is the way there, and the player picks which. Not built yet (2026-12-26) ([giants](notes/giants.md#limbs)) |
| Climbing a giant | The player can stand on and hold on to any part of one, even while it moves. Not built yet (2026-12-26) ([giants](notes/giants.md#the-loop-of-a-fight)) |
| Limits of a climb | Holding on to a giant costs stamina, and at 0 the player falls. The giant can shake the player off as an action. When the limb the player is on is part of an attack or slam, its impact throws them off. Not built yet (2026-12-26) ([giants](notes/giants.md#the-loop-of-a-fight)) |
| Giants and tiles | Arms and limbs like them pass through tiles, except while they could hit a player: then they stop at the first solid tile. Feet stand on the ground. Not built yet (2026-12-26) ([giants](notes/giants.md#giants-and-the-terrain)) |
| Giants' attacks | Only slams and other high-intensity attacks. Not built yet (2026-12-26) ([giants](notes/giants.md#the-torso-is-driven-and-the-limbs-lag)) |
| Turning | The player acts the new way at once, and the drawn body catches up in about 6 to 8 ticks. A giant's turn is an action of about 60 to 90 ticks, and it acts the new way only after it. The ticks are first values to tune. Some giants may be more or less symmetric. The player's is built, a giant's isn't yet (2026-12-26) ([kinematics](spec/kinematics.md#the-turn), [turning](notes/turning.md#giants)) |

## Open questions

Give a new question the next free number, Q38, and a recommendation. It isn't settled until the owner answers it. The reasoning behind the answers of 2026-12-26 is in [notes/](notes/).

- **Q28. Is a giant a `Creature`?** It could be a `Creature` with other parts, or a type of its own beside it. A `Creature` has one `hp`, a hitbox that leads, a balance and falls, and a giant has none of these. Recommended: a type of its own, which shares only the moves' timing and how hits are found. It is for [general-giant-arm](todo/general-giant-arm.md).
- **Q29. How is a limb's damage shown?** Cracks and missing pieces on the limb, a small bar beside one that was just hit, or both ([giants](notes/giants.md#limbs)). Recommended: cracks alone at first, in a few stages, and the bar only if they can't be read. It is for [general-giant-arm](todo/general-giant-arm.md).
- **Q30. What does a parry do to a giant's limb?** It throws the limb wide, for a longer opening; or it only saves the player; or giants can't be parried. Recommended: it throws the limb wide, by the limb's weight in place of the creature's, and some attacks are marked as too heavy to parry ([giants](notes/giants.md#limbs)). It is for [general-giant-floating](todo/general-giant-floating.md).
- **Q31. What keeps the player from the first giant's head?** It is too high until an arm breaks and the giant sinks; or it is covered by the arms; or it is armoured until both break. Recommended: too high, so that good terrain or a climb is another way there, and no rule has to be explained. It is for [general-giant-floating](todo/general-giant-floating.md).
- **Q32. How does an enemy choose what to do?** A list in its data file, of attacks with the conditions for each and how likely it is; or code for each enemy; or a fixed order of attacks. Recommended: the list, with chance from a seed kept in the `Instance`, so that replays still work and a new enemy needs no code. Giants and enemies the player's size would share it. It is for [general-giant-floating](todo/general-giant-floating.md) and [general-first-enemy](todo/general-first-enemy.md), whichever comes first.
- **Q33. How does the player move while holding on to a giant?** They crawl along it in any direction, or stay where they caught it, or only climb to the top of the part, as on a ledge. Recommended: they crawl, slowly, since stamina already limits how far. It is for [general-giant-climb](todo/general-giant-climb.md).
- **Q34. What does a walking giant do at a wall or a hole it can't cross?** It stops there and attacks from where it is, or it climbs, or its arena never has one ([giants](notes/giants.md#giants-and-the-terrain)). Recommended: it stops, and has an attack with a long reach, so that standing out of its way isn't a safe place to win from. It is for [general-giant-walking](todo/general-giant-walking.md).
- **Q35. What is the first enemy the player's size?** One with the iron axe, one with the iron sword, or one of each. Recommended: the axe. Its swing is slow enough to read, its moves are built, and a sword can keep the player down. It is for [general-first-enemy](todo/general-first-enemy.md).
- **Q36. What becomes of an enemy at 0 `hp`?** It falls and its body stays, or stays for a while and fades, or is gone at once. Recommended: it falls and fades after a few seconds, which uses the falls that are built and keeps the scene clear. It is for [general-first-enemy](todo/general-first-enemy.md).

## Notes

- 2026-12-22: Kinematics format (was Q4). Considered separate files linked by key, the same parts by key or inline, and going back to the old single file. Separate files won: the types and registries already exist, and parts can be shared between creatures. Inline parts can be added later without changing any file.
- 2026-12-22: Tick (was Q2). Considered 60 Hz and 120 Hz. 60 Hz won: combat is deliberate, so timing windows are many ticks long, and it leaves more room for many complex enemies. 120 Hz would halve the input delay for twice the work.
- 2026-12-22: Engine and Headless frame (was Q1). Considered a small real macroquad window, a software renderer and a patched miniquad. The owner chose a fourth: rewrite rendering in wgpu, a large change. wgpu can draw with no window, so the headless frame comes from the same code as the player's.
- 2026-12-22: Rewrite order (was Q5). Considered the rewrite first, partway through the kinematics rework, and just before headless frames. Partway won: the whole game can be compared before and after, and limb drawing is written once.
- 2026-12-22: 2D drawing (was Q7). Considered our own small layer, a vector library such as Vello, and a framework such as ggez. Our own won: the game draws only sprites, rectangles, lines and text, and the window and headless frames are sure to share one path.
- 2026-12-22: Headless formats and Content (was Q3). Considered JSON, RON, and JSON out with RON in, for headless files. The owner chose RON, and extended it to a large change: all JSON moves to RON over time, so the project ends with one format.
- 2026-12-26: Scale, Player's size and Player's speed (was Q10). Considered 32-pixel tiles with a player 2 x 4 tiles, 64-pixel tiles with the same player, the old scale with a camera that pulls back, and a player 3 tiles tall. The first won: giants fit in the view, the player's poses can still be read, and the ground matters at a lower speed.
- 2026-12-26: Giant's body (was part of Q15). Considered a driven torso with lagging limbs, a full ragdoll that moves by its own strength, and fully posed limbs. The first won: attacks keep authored timing and can be read, and the limbs still look heavy and move when hit.
- 2026-12-26: Killing a giant (was the rest of Q15). Considered a head or core that kills, having to break every limb, and a hidden shared total. The first won: which limb to break is a real choice, and each broken limb has a purpose.
- 2026-12-26: Kinds of enemy (was Q12). Considered a mix, giants only, and giants of several sizes. The mix won: short fights fill the road between giants and teach the controls, and the duel of the first fight stays in use.
- 2026-12-26: Player's swings (was Q11). Considered short, mobile swings for light weapons, long swings for every weapon, and short swings that a jump or dash can cancel. The first won: the player stays nimble in a fight, and a swing still commits.
- 2026-12-26: Giants and tiles, and Giants' attacks (was Q13). Considered arms that pass through tiles except in a slam, arms that pass through everything, and limbs that always collide. The owner chose the first and widened it: whatever could hit a player stops at a solid tile, so all of a giant's attacks can be hidden from. Arms don't snag the rest of the time.
- 2026-12-26: Turning (never had a number). Considered a player who acts at once with a giant whose turn is an action, a turn that delays everyone, and giants that never turn. The first won: the controls stay instant, and getting behind a giant is an opening. The owner added that some giants may be more or less symmetric.
- 2026-12-26: Limits of a climb (raised by Q14's answer). Considered stamina with a shake, a vital part that is covered until limbs break, and only the giant's movement. The first won: a climb is a short, risky raid, so the limbs still matter. The owner added that the impact of a limb's attack throws off whoever is on it.
- 2026-12-26: One-block steps (was Q17 and Q21). Going up, considered every creature however it moves, walks and moves but not pushes, and a free walk only. The first won: small bumps never decide a fight. Going down, considered the same, a free walk only, and falling. The first won: a slope is then ground in both directions.
- 2026-12-26: Change of speed and Forgiven jump press (was Q16). Considered 6 ticks to full speed on the ground and in the air, a slower change in the air, and full speed at once. The first won: the body has weight without delay, and a jump can still be steered.
- 2026-12-26: Ledge climb (was Q18). Considered hanging until W climbs, a catch that climbs at once, and hanging with a jump away and light hits that only shake. The first won, with the third for later: the player picks the moment to go up, and it works as holding on to a giant will.
- 2026-12-26: Light weapon (was Q19, and Q22 for its slot). Considered an iron sword with its own moveset, a light axe that uses the axe's moves, and a quicker iron axe. The first won: light and heavy can be compared, and the dummy's axe stays slow enough to read.
- 2026-12-26: Hits on a fallen creature (was Q23, raised by the iron sword). A slash comes every 30 ticks and a fall lasts about 52, so an attacker who keeps clicking can sometimes hit a creature each time it gets up. Considered that a creature getting up takes the `hp` and isn't knocked down again, keeping it as it is, and shorter falls for light hits. The owner keeps it as it is for now: nothing but the player has a sword yet.
- 2026-12-26: How the player's body turns (was Q24). Considered each part by itself, the whole body squashed and mirrored at once, and only the pose moving with the sprites mirrored in one tick. The first won: the axe neither flips nor flattens with the body, and giants can use the same rule.
- 2026-12-26: A parry during a turn (was Q25). Considered that it works at once, waits for the turn, or hurries it. The first won: the controls stay instant, and the picture is behind the rule for a tenth of a second at most.
- 2026-12-26: Stamina (was Q26). Considered every creature with a pause and a quick return, every creature at a steady rate, and the player alone. The first won: one rule holds for both sides of a duel, and stopping is a choice.
- 2026-12-26: Showing stamina (was Q27). Considered bars in a corner, a small bar by each creature while it isn't full, and the pose alone. The first won: what the player weighs before every swing is exact and always in one place.
- 2026-12-28: Light hits on a ledge (was Q37). Considered the push against a number in the params file, a field in each move's file, and the balance rule used on the ground. The first won: weight counts, every new move has an answer, and it can be tuned apart from fights on the ground.
