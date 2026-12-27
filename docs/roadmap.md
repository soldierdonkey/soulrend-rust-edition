# Roadmap

The order of the open work, and what comes later. Open work is a todo ([todo/README.md](todo/README.md)), listed in [TODO.md](TODO.md).

## Now: a game that starts

1. `kinematics-rework`, part 1: creating an instance works again. Done.
2. `rendering-wgpu`: the game moves from macroquad to wgpu, and looks the same ([rendering](features/rendering.md)). Done.
3. `kinematics-rework`, part 2: the player is drawn ([kinematics](features/kinematics.md)). Done.

## Next: the agentic headless tools

They let an agent run the game, see it and check it without a person at the keyboard. They come before new gameplay, because every later change is checked with them. The first four need no graphics driver.

1. `data-asset-check`: one command says whether every asset is sound ([data](features/data.md)). Done.
2. `main-loop-fixed-tick`: the simulation steps at a fixed rate, so a run can be repeated. The rest builds on it ([main-loop](features/main-loop.md)). Done.
3. `headless-render-sim-run`: run the simulation for N ticks from the command line and print the state ([headless-render](features/headless-render.md)). Done.
4. `debug-tools-test-scenes`: small named scenes to run it in ([debug-tools](features/debug-tools.md)). Done.
5. `headless-render-frame`: save a frame as a PNG ([headless-render](features/headless-render.md)). Done.
6. `debug-tools-replays`: record the player's input, and play it back in a window or headless ([debug-tools](features/debug-tools.md)). Done.
7. `headless-render-screens`: save any menu screen, with the mouse where you say ([headless-render](features/headless-render.md)). Done.
8. `debug-tools-overlay`: draw hitboxes and the collision state, in a window or a PNG ([debug-tools](features/debug-tools.md)). Done.
9. `debug-tools-frame-log`: measure the frame time ([debug-tools](features/debug-tools.md)). Done.
10. `general-headless-workflow`: the rules, skills and CI use the tools ([agent-commands](features/agent-commands.md)). Done.

`data-params-file`: the numbers to tune are in one file, and `--data` tries others without a rebuild ([data](features/data.md)). Done. It came after `movement-snap-to-far-side` ([movement](features/movement.md), done), a fault that tuning the jump could have brought into play. `menus-close-crash`: Close in the inventory closes it ([menus](features/menus.md)). Done. `menus-inventory-key`: E opens the inventory in play ([menus](features/menus.md)). Done. Moving content [from JSON to RON](spec/data.md#from-json-to-ron) runs alongside everything, a file at a time.

`menus-gui-rework`: how screens are laid out, clicked and drawn is reworked ([menus](features/menus.md)). Done. It comes before the revised inventory, which builds on it.

`menus-inventory-grid`: the 18 main slots are on the inventory screen ([menus](features/menus.md)). Done.

## Then: the first fight

`general-first-fight`: the player and a dummy trade blows, with moves as data, balance, parries by rules, and falls ([combat](features/combat.md)). Done. It comes before enemies, which will use the same moves.

## Then: the new scale and movement

`general-scale-and-movement`: finer tiles, a player of 2 x 4 blocks, steps walked up, a ledge climb and light swings ([movement](features/movement.md), [combat](features/combat.md)). Done. It comes before giants, which need the wider view and ground that is a defence.

## Then: the player's kind of body

`general-player-body`: the player and creatures of their size turn without snapping, and their swings and parries cost stamina ([todo](todo/general-player-body.md)). It comes before giants, which need stamina for holding on, and before enemies the player's size, which use the same body. Built, and waits for the owner to check it in the running game.

## Later

With no todo yet. All but the first and the last are from the old readme:

- A revised inventory, beyond the grid above.
- Items defined by data alone, with conditionals in the data for special behaviour.
- A structure-based world generator in place of noise.
- Static fluids.
- Enemies with their own movesets.
- More of combat ([what the first fight left out](spec/combat.md#deferred)), death and the roguelite loop.
- More of the ledge climb: a jump away from the wall, and light hits that only shake the player ([movement](spec/movement.md#deferred)).
- Giants, and how they turn ([giants](notes/giants.md), [turning](notes/turning.md)).
