# architecture

The Cargo workspace in `game/`: four crates, the pinned toolchain, and a script that checks which crate may depend on which. Behaviour is in the spec: [architecture](../spec/architecture.md).

## Files

- `game/Cargo.toml`: the virtual workspace, the shared dependency versions, the shared lints
- `game/Cargo.lock`: the resolved versions
- `game/rust-toolchain.toml`: the pinned toolchain, with clippy and rustfmt
- `game/scripts/check-crate-graph.sh`: checks the crate graph's rules with `cargo tree`
- `game/crates/data/Cargo.toml`, `game/crates/sim/Cargo.toml`, `game/crates/render/Cargo.toml`, `game/crates/game/Cargo.toml`: each crate's manifest
- `game/crates/data/src/lib.rs`, `game/crates/sim/src/lib.rs`, `game/crates/render/src/lib.rs`: each library's module list

## How it works

Every shared dependency's version is set once, in `[workspace.dependencies]`, and each crate names it with `.workspace = true`. `default-members` is `crates/game`, so a plain `cargo run` from `game/` runs the game; pass `--workspace` to build or test everything.

The script reads each crate's normal dependencies, for every system and with every feature. Dev and build dependencies aren't read, so the rules don't cover them.

## Config / tunables

None.

## Tests

- `./scripts/check-crate-graph.sh`, from `game/`.

## Changes

- 2026-12-24: the shared lints in `game/Cargo.toml` declare `no_graphics`, which CI builds with ([agent-commands](agent-commands.md#how-it-works)).
- 2026-12-23: `game` has a build script, with the standard library only, which names the build for [replays](debug-tools.md).
- 2026-12-23: `game` depends on `ron` and `serde`, already in the workspace, to print a headless run's state. No version in `game/Cargo.lock` changed.
- 2026-12-23: the script looks for wgpu, winit and `raw-window-handle` in `data` and `sim`, in place of macroquad and miniquad. It now also sees dependencies for other systems and optional ones. By hand: in a scratch copy, it caught each of them added to either crate, and wgpu's parts `wgpu-core` and `wgpu-hal`.
- 2026-12-23: macroquad is gone from the manifests, and 14 packages from `game/Cargo.lock`. No other version changed; `glam` stays at 0.27. macroquad had turned on `glam`'s `scalar-math`, which is now off. It doesn't affect `Vec2`, the only `glam` type in use: a scratch test of 20,000 movement steps gave the same bits before and after.
- 2026-12-23: `game` depends on winit 0.30. No version already in `game/Cargo.lock` changed. No code uses macroquad any more, but it is still in the manifests.
- 2026-12-23: `render` depends on `fontdue` 0.9.5, to make the letters. macroquad uses the same one, so it moved from 0.9.3 in `game/Cargo.lock`, with `ttf-parser` from 0.21 to 0.25. The letters are identical.
- 2026-12-23: `render` depends on `png` 0.18, to decode the sprites. `game/Cargo.lock` keeps 0.17 beside it until macroquad goes, and no other version changed.
- 2026-12-22: `render` depends on wgpu, and on pollster to wait for its async calls. The versions already in `game/Cargo.lock` are unchanged.
- 2026-12-22: `render` and `game` depend on `glam` themselves, not only through macroquad. The version is unchanged.
- 2026-12-22: split the single `Soulrend-Rust-Edition` crate into `data`, `sim`, `render` and `game`; the binary is now `game`. By hand: the old and new builds, with the same capture code and the same repaired JSON added to copies of both, printed the same registries and drew identical frames of the main menu, both instance screens, a walk with jumps, the inventory and a tooltip.
- 2026-12-22: moved the workspace, with `assets/`, `scripts/` and the toolchain file, from the repo root into `game/`, at the owner's request.

## Gotchas

- Run `cargo` from `game/`. From the repo root it finds no `Cargo.toml`, and rustup misses the pinned toolchain.
- `clippy::new_without_default` is off for the workspace: `new()` is the constructor everywhere, and some read the registries.
