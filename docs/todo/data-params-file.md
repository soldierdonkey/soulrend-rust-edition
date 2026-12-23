# data-params-file

Move the tuning numbers to one RON file, so they are found, changed and tried in one place (rule 9 of [AGENTS.md](../../AGENTS.md)).

- **Feature:** `data` ([doc](../features/data.md))
- **Added:** 2026-12-22
- **Progress:** 0/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** no gameplay or size number is a literal in `sim`, `render` or `game`, and `--data DIR` tries edited values without a rebuild.

## Steps

- [ ] Add `Params` in `data`, read from `game/assets/config/params.ron`: gravity, walk speed, jump speed, friction, the skin, the terrain's numbers, the start position, `Attributes` and `Stats`. A field that is missing or misspelt is an error that names it.
- [ ] Pass `Params` to `sim::step` and the generator, rather than reading a global, so a test can use its own.
- [ ] Move the sizes in `consts.rs` that are choices. `TILE_SIZE` and the canvas size may stay constants; say why if they do.
- [ ] Add `--data DIR`, which reads `params.ron` from there over the embedded one.
- [ ] Tests: the embedded file parses, and today's values are unchanged.
- [ ] Rewrite rule 9 and the **Config / tunables** tables to point at the file.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/data/src/params.rs` (new), `game/crates/data/src/consts.rs`
- `game/assets/config/params.ron` (new)
- `game/crates/sim/src/movement.rs`, `game/crates/sim/src/scene.rs`, `game/crates/sim/src/terrain/hills.rs`, `game/crates/sim/src/player/`
- `AGENTS.md`

## Notes

- 2026-12-22: files in `game/assets/config/` are read by path, not by a registry, so `params.ron` needs its own line in `init`.
- 2026-12-22: after [main-loop-fixed-tick](main-loop-fixed-tick.md), which decides what `sim::step` takes.
