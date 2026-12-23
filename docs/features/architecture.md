# architecture

The Cargo workspace: four crates, the pinned toolchain, and a script that checks which crate may depend on which. Behaviour is in the spec: [architecture](../spec/architecture.md).

## Files

- `Cargo.toml`: the virtual workspace, the shared dependency versions, the shared lints
- `Cargo.lock`: the resolved versions
- `rust-toolchain.toml`: the pinned toolchain, with clippy and rustfmt
- `scripts/check-crate-graph.sh`: checks the crate graph's rules with `cargo tree`
- `crates/data/Cargo.toml`, `crates/sim/Cargo.toml`, `crates/render/Cargo.toml`, `crates/game/Cargo.toml`: each crate's manifest
- `crates/data/src/lib.rs`, `crates/sim/src/lib.rs`, `crates/render/src/lib.rs`: each library's module list

## How it works

Every shared dependency's version is set once, in `[workspace.dependencies]`, and each crate names it with `.workspace = true`. `default-members` is `crates/game`, so a plain `cargo run` runs the game; pass `--workspace` to build or test everything.

The script reads each crate's normal dependencies, so a dev dependency isn't held to the rules.

## Config / tunables

None.

## Tests

- `./scripts/check-crate-graph.sh`.

## Changes

- 2026-12-22: split the single `Soulrend-Rust-Edition` crate into `data`, `sim`, `render` and `game`; the binary is now `game`. By hand: the old and new builds, with the same capture code and the same repaired JSON added to copies of both, printed the same registries and drew identical frames of the main menu, both instance screens, a walk with jumps, the inventory and a tooltip.

## Gotchas

- `clippy::new_without_default` is off for the workspace: `new()` is the constructor everywhere, and some read the registries.
