# architecture

## Summary

The game is a Cargo workspace of four crates, in `game/`. The split keeps the rules of the game free of the window, so tests and headless tools can run them.

## Decisions

- The Engine row in [decisions](../decisions.md#decisions).
- The Workspace row in [decisions](../decisions.md#decisions).

## Model

- **`data`**: the embedded assets, the serde types they parse into, the registries, `global_panic!`, and the constants more than one crate uses.
- **`sim`**: the world and its rules: the instance, scenes, tiles, creatures and the player, movement, combat, items held, kinematics state. Its `Rect` is the one `render` and `game` use too.
- **`render`**: the graphics device, textures, the font, and drawing that doesn't know about menus or game states.
- **`game`**: the binary. The window, input, game states, menus and the main loop.

## Behaviour

### Crate graph

```mermaid
flowchart LR
    data --> sim
    data --> render
    sim --> render
    data --> game
    sim --> game
    render --> game
    wgpu([wgpu]) --> render
    winit([winit]) --> game
```

An arrow points from a crate to the crate that uses it. The rules, checked by `game/scripts/check-crate-graph.sh`:

- `data` depends on none of our crates.
- `data` and `sim` never depend on a graphics or window library: wgpu, winit or any other. The script looks for wgpu, winit and `raw-window-handle`, which most such libraries depend on. It wouldn't notice one that uses none of them.
- `sim` never depends on `render` or `game`.
- `render` never depends on `game`. It reads `sim`'s types and never changes them.

`sim`, `render` and `game` use `glam` directly, in the one version the workspace sets, so `Vec2` is one type in every crate.

## Interfaces

Everything runs on one thread, the main thread. The registries, the font and the debug flag are process-wide statics.

## Tunables

None.

## Edge cases

- **Methods across crates:** Rust doesn't allow `impl Player` in `render` or `game`. Drawing and input are functions that take the type, such as `draw_creature(canvas, &creature, …)`.

## Deferred

None.

## Rationale

Before 2026-12-22 this was one crate, where the simulation used the graphics library's types and drew itself, so nothing could run without a window. `render` reads `sim` directly rather than through a snapshot, because everything is on one thread; a snapshot crate would earn its place if drawing moved to another thread.
