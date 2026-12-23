# Vision

What the game is and what it should feel like. Design decisions are in [decisions.md](decisions.md), and the order of the work is in [roadmap.md](roadmap.md).

## What it is

A 2D remake of the Minecraft modpack *Soulrend - Dark Fantasy RPG Soulslike*. In spirit it is still a Minecraft modpack: a side view, Terraria-like pixels and blocks, on a map the player can't destroy.

- **Dark fantasy** is the look: medieval weapons and magic. No guns, no cars.
- **RPG** is the progression: little of it is lost, and skill trees matter.
- **Soulslike** is the combat: enemies are complex and so are the player's attacks. Every move is a decision, and mashing is punished.
- **Roguelite** is what this edition adds: some progress is kept on death, but large parts of the game are played again. There are no corpse runs to recover from a mistake.

## What it should feel like

- **Deliberate.** Enemies have their own movesets, as in soulslikes, and are read and answered.
- **Punishing but fair.** A death costs something real, and the player can see why it happened.

## Priorities

- **Data-driven.** Items are defined almost entirely by data, as in the Origins mod, with special behaviour as conditionals inside the JSON. Screens, windows, palettes and tiles already work this way.

## Non-goals

- Multiplayer.
- Destructible terrain.
