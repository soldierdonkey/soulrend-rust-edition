# Systems spec

One file per system: its model, behaviour and interfaces. New spec files start from [_template.md](_template.md).

## Where each fact lives

- [decisions](../decisions.md): what was chosen, one short row per decision, linking the spec section with the details.
- This spec: how each system works.
- [features](../features/): docs that come with code. They cover files, tests and changes, and link here for behaviour.

A spec file describes what is built. A part that isn't built yet is marked **(planned)** and links its todo.

## Parts

- Foundations: [architecture](architecture.md) (the crates), [main-loop](main-loop.md) (the frame and the game states), [data](data.md) (assets and registries)
- Simulation: [movement](movement.md), [world](world.md), [kinematics](kinematics.md), [items](items.md)
- Presentation: [rendering](rendering.md), [menus](menus.md)
- Tooling: [headless-render](headless-render.md), [debug-tools](debug-tools.md) (both partly planned)

Read architecture, main-loop and data first.

## Diagrams

Diagrams are Mermaid. Draw one where there are three or more states, or where data crosses a crate boundary. Otherwise prose is enough.
