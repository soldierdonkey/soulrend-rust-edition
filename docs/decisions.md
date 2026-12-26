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
| Player's size | A hitbox 1 block wide and 2 tall (2026-12-23) ([kinematics](spec/kinematics.md#the-files)) |
| Parries | Decided by rules, not by weapons touching (2026-12-25) ([combat](spec/combat.md#parries)) |
| Parried strikes | The strike does nothing, and pushes the attacker away from the defender. It counts as the attacker's own swing: by itself it makes a stumble at most, never a fall (2026-12-25) ([combat](spec/combat.md#parries)) |
| Parry lines | Each parry move lists the lines it covers, so the weapon decides. A moveset has a list of parries, for the player to pick between later (2026-12-25) ([combat](spec/combat.md#parries)) |
| Knockback | A push moves the hitbox, through the ordinary tile collision, so a hit can knock a creature off a ledge. Bodies still don't push each other (2026-12-25) ([combat](spec/combat.md#push)) |
| Pushed into a wall | At or above a set speed the creature falls, whatever pushed it. Below it, the push ends there (2026-12-25) ([combat](spec/combat.md#push)) |
| Falls | Our own small simulation in `sim`, of a point at each joint. No physics library (2026-12-25) ([combat](spec/combat.md#falls)) |
| Getting up | A fallen body leads and the hitbox follows. It stays down until there is room to stand, and crawls to find it (2026-12-25) ([combat](spec/combat.md#getting-up)) |
| Hits on a fallen creature | They take `hp` and push the body, and its wait to get up starts again (2026-12-25) ([combat](spec/combat.md#getting-up)) |
| Creature weight | The sum of the weights of its body's parts, from their files (2026-12-25) ([combat](spec/combat.md#push)) |
| Moving during a move | A move says how much of the walk speed is left in each phase. No jump starts until it ends, and one begun in the air keeps its flight (2026-12-25) ([combat](spec/combat.md#moving-during-a-move)) |
| Flight during a move | In the air during a move, A and D do nothing: the horizontal speed stays as it was until the creature lands or the move ends, and `friction` doesn't slow it (2026-12-25) ([combat](spec/combat.md#moving-during-a-move)) |
| Length of a stumble | Until the creature has caught itself, and at least until the move it ended would have been over. One that a parry causes also lasts at least as long as the parry's file says (2026-12-25) ([combat](spec/combat.md#the-states), [parries](spec/combat.md#parries)) |
| Cause of a stumble | A creature's own missed swing, or being parried. A hit alone makes a flinch, a step or a fall (2026-12-25) ([combat](spec/combat.md#the-states)) |
| A hit soon after a miss | A hit counts at least as much as it would alone, so the push of a creature's own miss never softens it (2026-12-25) ([combat](spec/combat.md#the-states)) |
| Fight buttons | The left mouse button strikes and the right one parries (2026-12-25) ([combat](spec/combat.md#moves)) |
| At 0 `hp` | The dummy falls, and gets up with full `hp`. The player's `hp` stops at 1, until the roguelite loop brings death (2026-12-25) ([combat](spec/combat.md#hits)) |
| Swinging dummy | It starts a swing every 120 ticks, a constant beside its test scenes, and turns to face the player as it starts each one (2026-12-25) ([combat](spec/combat.md#the-dummy)) |
| Weapon in hand | The item in the hotbar slot picked with 1 to 9. A new player has `test:iron_axe` in the first. Play shows the nine slots, with the picked one marked, but not under an open screen (2026-12-25) ([items](spec/items.md#the-weapon-in-hand)) |
| Duck | A pose while S is held. It lowers the body, not the hitbox, far enough that a thrust at head height passes over, and slows the walk (2026-12-25) ([kinematics](spec/kinematics.md#the-duck)) |

## Open questions

Give a new question the next free number, Q16, and a recommendation. It isn't settled until the owner answers it. Q10 to Q15 were added on 2026-12-26, and the reasoning is in [notes/](notes/).

- **Q10: How large are the player and the tiles, and how fast is the player?** Today a tile is 128 canvas pixels, and the player is 1 x 2 tiles and walks 7 tiles/s. *Recommended:* tiles of 32 pixels, a player of 2 x 4 tiles, 9 tiles/s, a jump 5 tiles high, and one-tile steps walked up with no key. The numbers are to be tuned; the scale is the decision ([scale-and-movement](notes/scale-and-movement.md#scale)).
- **Q11: How much does the player's own swing hold them?** Today it lasts 69 ticks at 40% of the walk or less. *Recommended:* about 30 ticks for a light weapon and around 60% of the walk, still with no turn, new jump or cancel ([scale-and-movement](notes/scale-and-movement.md#the-players-own-attacks)).
- **Q12: Is every enemy a giant?** *Recommended:* no. Some are the player's size, with the player's kind of body, so that not every fight is a boss fight ([giants](notes/giants.md#fewer-larger-encounters)).
- **Q13: Do a giant's limbs pass through tiles?** *Recommended:* arms do, except that a slam stops at the first solid tile, and feet stand on the ground ([giants](notes/giants.md#giants-and-the-terrain)).
- **Q14: Can the player stand on or climb a giant?** *Recommended:* not at first. It suits the platforming, but needs a player who can stand on something that moves.
- **Q15: What kills a giant, and is its body a full ragdoll?** *Recommended:* the head or core kills it, and breaking limbs is how to reach that. Its torso is driven and its limbs lag behind authored poses; only a broken limb or a dead body is limp ([giants](notes/giants.md#the-torso-is-driven-and-the-limbs-lag)).

## Notes

- 2026-12-22: Kinematics format (was Q4). Considered separate files linked by key, the same parts by key or inline, and going back to the old single file. Separate files won: the types and registries already exist, and parts can be shared between creatures. Inline parts can be added later without changing any file.
- 2026-12-22: Tick (was Q2). Considered 60 Hz and 120 Hz. 60 Hz won: combat is deliberate, so timing windows are many ticks long, and it leaves more room for many complex enemies. 120 Hz would halve the input delay for twice the work.
- 2026-12-22: Engine and Headless frame (was Q1). Considered a small real macroquad window, a software renderer and a patched miniquad. The owner chose a fourth: rewrite rendering in wgpu, a large change. wgpu can draw with no window, so the headless frame comes from the same code as the player's.
- 2026-12-22: Rewrite order (was Q5). Considered the rewrite first, partway through the kinematics rework, and just before headless frames. Partway won: the whole game can be compared before and after, and limb drawing is written once.
- 2026-12-22: 2D drawing (was Q7). Considered our own small layer, a vector library such as Vello, and a framework such as ggez. Our own won: the game draws only sprites, rectangles, lines and text, and the window and headless frames are sure to share one path.
- 2026-12-22: Headless formats and Content (was Q3). Considered JSON, RON, and JSON out with RON in, for headless files. The owner chose RON, and extended it to a large change: all JSON moves to RON over time, so the project ends with one format.
