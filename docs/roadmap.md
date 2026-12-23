# Roadmap

The order of the open work, and what comes later. Open work is a todo ([todo/README.md](todo/README.md)), listed in [TODO.md](TODO.md).

## Now: a game that starts

1. [kinematics-rework](todo/kinematics-rework.md), the asset files and the size test: creating an instance works again.
2. The wgpu rewrite, with no todo yet: [rendering](spec/rendering.md#the-wgpu-rewrite-planned) moves off macroquad, and looks the same.
3. The rest of [kinematics-rework](todo/kinematics-rework.md): the player is drawn.

## Next: the agentic headless tools

They let an agent run the game, see it and check it without a person at the keyboard. They come before new gameplay, because every later change is checked with them. The first four need no window.

1. [data-asset-check](todo/data-asset-check.md): one command says whether every asset is sound.
2. [main-loop-fixed-tick](todo/main-loop-fixed-tick.md): the simulation steps at a fixed rate, so a run can be repeated. The rest builds on it.
3. [headless-render-sim-run](todo/headless-render-sim-run.md): run the simulation for N ticks from the command line and print the state.
4. [debug-tools-test-scenes](todo/debug-tools-test-scenes.md): small named scenes to run it in.
5. [headless-render-frame](todo/headless-render-frame.md): save a frame as a PNG.
6. [debug-tools-replays](todo/debug-tools-replays.md): record the player's input, and play it back in a window or headless.
7. [headless-render-screens](todo/headless-render-screens.md): save any menu screen, with the mouse where you say.
8. [debug-tools-overlay](todo/debug-tools-overlay.md): draw hitboxes and the collision state, in a window or a PNG.
9. [debug-tools-frame-log](todo/debug-tools-frame-log.md): measure the frame time.
10. [general-headless-workflow](todo/general-headless-workflow.md): the rules, skills and CI use the tools.

[data-params-file](todo/data-params-file.md) can go anywhere after the fixed tick. Moving content [from JSON to RON](spec/data.md#from-json-to-ron-planned) runs alongside everything, a file at a time.

## Later

From the old readme, with no todo yet:

- Items defined by data alone, with conditionals in the data for special behaviour.
- A structure-based world generator in place of noise.
- Static fluids.
- Enemies with their own movesets.
- Combat, death and the roguelite loop.
