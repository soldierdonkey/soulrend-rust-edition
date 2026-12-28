# Soulrend Rust Edition

A 2D, side-view, roguelite remake of the Minecraft modpack *Soulrend - Dark Fantasy RPG Soulslike*, written in Rust with [wgpu](https://docs.rs/wgpu/latest/wgpu/) and [winit](https://docs.rs/winit/latest/winit/) ([decisions](docs/decisions.md#decisions)). What it is and why: [docs/vision.md](docs/vision.md).

**Status:** early. The main menu, the instance screens, tile scenes with generated hills, movement and collision, the inventory and item tooltips exist. The player is drawn as a body whose legs step as it walks; its textures are placeholders. The first fight can be played in a test scene: the player swings and parries with an axe, against a dummy that swings back. A new instance has nobody to fight yet.

## Repository layout

| Path | What it is |
| --- | --- |
| `game/` | The Rust project: `Cargo.toml`, the pinned toolchain and `target/` |
| `game/crates/` | The workspace's crates, one per folder. What goes where: [AGENTS.md](AGENTS.md#where-things-go). |
| `game/assets/` | Textures, the font and the data files (JSON, moving to RON), embedded in the binary |
| `game/scripts/` | Dev scripts: `check.sh` runs every check, and `check-crate-graph.sh` is one of them |
| `docs/` | Contributor docs. See [docs/README.md](docs/README.md). |
| `.claude/` | Claude Code commands and skills (`/resolve`, `/bulk-todo`, `/detailed-complete`). See [agent-commands](docs/features/agent-commands.md). |
| `.github/` | The checks that run on GitHub for every push to `master`. See [agent-commands](docs/features/agent-commands.md#how-it-works). |
| `CHANGELOG.md` | Changes a player would notice, newest first |

For a map of every file and the feature it belongs to, see **[docs/feature-map.md](docs/feature-map.md)**.

## Running

`cargo run`, from `game/`, opens the game fullscreen. It needs a graphics driver for Metal (macOS), Vulkan (Linux or Windows) or DirectX 12 (Windows). Linux and Windows haven't been tried since it moved to wgpu.

`cargo run -- --check assets` lists what is wrong with the asset files, and opens no window.

`cargo run -- --data DIR` plays with the numbers in `DIR/params.ron`, such as the walk speed, in place of those in `game/assets/config/params.ron`, with no rebuild ([data](docs/spec/data.md#trying-other-values)).

`cargo run -- --test-scene duel` starts the fight, in a test map with no menu first. The other scenes are in [debug-tools](docs/spec/debug-tools.md#test-scenes).

When the game closes, it prints how long its frames took ([the frame log](docs/spec/debug-tools.md#the-frame-log)). `--seconds N` closes it by itself, and `--no-vsync` doesn't wait for the display.

| Key | What it does |
| --- | --- |
| Space, Escape | Go forward and back through the instance screens; Escape leaves an instance, or closes the inventory if it is open |
| A, D | Walk. After a fall with no room to stand, crawl |
| W | Jump |
| Left Shift | Hold it in the air to catch a ledge and hang from it. A press of W climbs up, W with the direction away from the wall jumps off it, and letting go drops |
| S | Duck, while on the ground. The walk is slower |
| Left mouse button | Swing the weapon in hand. The player slows down, and can't turn or jump until the swing ends |
| Right mouse button | Parry with the weapon in hand: face the attacker and press just before the blow lands. The player slows down, and can't turn or jump until the parry ends |
| 1 to 9 | Pick a hotbar slot. A weapon in it is in the player's hand. A new player has an axe in 1 and a sword in 2 |
| E | Open or close the inventory. The world keeps running, and the player ignores the keys |
| Comma | Show or hide the debug overlay: each creature's hitbox, velocity, position and `hp`, the solid tiles near it, and what a swing covered and hit |
| Period | Print this frame's debug output |

`./scripts/check.sh`, from `game/`, builds the game and runs every test and check. They are listed in rule 7 of [AGENTS.md](AGENTS.md).

## Workflow

- Commit directly to `master`. Nothing is pushed unless the owner asks.
- Contributors, both people and agents: read [AGENTS.md](AGENTS.md) for the documentation, testing and commit rules.
- Open work is in [docs/TODO.md](docs/TODO.md). When there are open questions, settle them with `/resolve docs/decisions.md`.

## Credits

For now the game uses textures from [Faithful 32x](https://www.curseforge.com/minecraft/texture-packs/faithful-32x). They are for development only.

The font, Soulrend MC, was made by the project owner.
