# AGENTS.md

Rules for contributors (people and agents) working in this repo. For the project layout, see [README.md](README.md).

**Start with [docs/feature-map.md](docs/feature-map.md).** It maps every file to a feature name, so use it to find what a change touches. Keep it current: when you add, move or remove files, or add a feature, update the map and the index in [docs/README.md](docs/README.md) in the same commit.

**Before working on a system, read its file in [docs/spec/](docs/spec/README.md).** Behaviour lives in the spec; feature docs link to it.

Settled design decisions are in [docs/decisions.md](docs/decisions.md). If a change would contradict one, ask first, then update its row. A row says only what was chosen and links the spec section; the details go in the spec, and a change updates both in the same commit. Open questions are listed there too. Don't build anything that depends on an open question until it's resolved (`/resolve docs/decisions.md`).

## Rules

1. **Document every feature.** Each feature gets `docs/features/<feature-name>.md`, created from [docs/_template.md](docs/_template.md). Feature docs cover files, data flow, tests and changes, for contributors.
2. **Update docs after every change.** If you touch a feature's files, update its doc in the same commit.
3. **Map files to changes.** Each feature doc has a **Files** section that lists every relevant path: repo-relative, one per line, in backticks. Add new paths as you touch them.
4. **Keep it greppable and consistent.**
   - Use one kebab-case feature name everywhere: the doc filename, the doc title, the `docs/README.md` index row, the CHANGELOG entry and the commit prefix.
   - Use exact names in docs (type, field and file names), not paraphrases.
   - Use the terms in [docs/README.md](docs/README.md#terms). Grep for old usages before renaming anything.
   - Put each fact in one place and link to it.
5. **Keep commits small.**
   - One logical change per commit.
   - Stage only the intended files (`git add <paths>`, never `git add -A`).
   - Prefix the message with the feature name, for example `movement: snap to the tile face on landing`.
     - Repo-wide files with no feature: use the file name (`readme:`, `agents:`).
     - Work spanning several features: `general:`.
   - Docs go in the same commit as the change they describe.
6. **Update the changelog.** For every change a player would notice, add a line to the topmost (unreleased) section of [CHANGELOG.md](CHANGELOG.md), starting with the feature name.
7. **Test before committing.**
   - Run `./scripts/check.sh` from `game/`, the workspace root, before every commit that touches code or assets. It runs every check below, goes on after a failure, and ends with `checks: ok` or the names of those that failed. To run one alone, pass `--workspace` as written: `default-members` is `game` alone.

     | Check | Command |
     | --- | --- |
     | Build | `cargo build --workspace` |
     | Tests | `cargo test --workspace --no-fail-fast` |
     | Lints, no warnings | `cargo clippy --workspace --all-targets -- -D warnings` |
     | Formatting | `cargo fmt --all --check` |
     | Crate graph rules | `./scripts/check-crate-graph.sh` |
     | Assets | `cargo run -- --check assets` |

   - Then run the command for what you changed, from `game/`, and look at what it gives. Swap in the scene, the keys and the path that show your change:

     | Change | Command | Then |
     | --- | --- | --- |
     | An asset file | `cargo run -- --check assets` | Fix each line it prints. If the asset is drawn, do that row too |
     | A rule in `sim` | `cargo run -- --headless --test-scene wall --hold right --ticks 60 --every 10` | Read where the player goes ([the dump](docs/spec/headless-render.md#the-state-dump), [the scenes](docs/spec/debug-tools.md#test-scenes)). Write a `sim` test too |
     | A rule that needs timed input, such as a jump | `cargo run -- --headless --script crates/game/tests/scripts/jump_the_gap.ron --every 10` | The same, with [a script](docs/spec/debug-tools.md#the-format) of your own. What the owner recorded with `--record` plays in the same way |
     | A number in the params file | `cargo run -- --headless --script crates/game/tests/scripts/jump_the_gap.ron --data target/headless` | Before it, `mkdir -p target/headless && cp assets/config/params.ron target/headless/`, and edit the copy. Compare with the same run without `--data` |
     | Anything drawn in play | `cargo run -- --headless --test-scene wall --ticks 60 --out target/headless/wall.png` | Open the PNG and say what it shows. `--camera X,Y` looks elsewhere ([the frame](docs/spec/headless-render.md#the-frame)) |
     | Movement or collision, seen | `cargo run -- --headless --test-scene wall --hold right --ticks 60 --overlay --out target/headless/overlay.png` | The same. [The overlay](docs/spec/debug-tools.md#the-overlay) shows the hitbox, the solid tiles near it and the velocity |
     | A menu screen, a widget or a tooltip | `cargo run -- --headless --screen soulrend:inventory --mouse 400,210 --out target/headless/inventory.png` | The same. `--press`, `--click` and `--item` are in [a menu screen](docs/spec/headless-render.md#a-menu-screen). `cargo run -- --headless --list-screens` lists the keys |
     | How long a frame takes | `cargo run --release -- --script crates/game/tests/scripts/frame_log.ron --seconds 30 --no-vsync` | **Opens the game fullscreen: ask the owner before each run.** It prints [the frame times](docs/spec/debug-tools.md#the-frame-log) when it closes. Compare the 99% of `frame` and `work` with [the target](docs/spec/debug-tools.md#the-target) |

   - **With neither `--headless` nor `--check`, the game opens fullscreen on the owner's display.** Agents never run it that way unasked.
   - If a change shouldn't alter a picture, save it before and after to two paths, and compare them with `cmp`. That holds on one machine only. With `--click`, compare what it prints too.
   - `--out` and the tests that draw need a GPU or a software graphics driver, but no display. Every option: `cargo run -- --help`.
   - Put game rules in `sim` and cover them with a `sim` test: it needs no window, so an agent can run it.
   - **Mark a test that opens a graphics device** with `#[cfg_attr(no_graphics, ignore = "draws")]`, under `#[test]`. CI has no graphics driver and leaves those out; an unmarked one fails there. `./scripts/check.sh` runs them all ([CI](docs/features/agent-commands.md#how-it-works)).
   - A change that a player would see (anything drawn, simulated or driven by input) still needs a look in the running game (`cargo run` from `game/`, by the owner). A PNG can't show how the game feels or moves, so say what was checked by hand, or that it wasn't.
   - If a check doesn't exist yet, say so; don't skip it silently.
8. **Commit once a change works.** When the checks in rule 7 pass, or the owner confirms the change works, commit it without waiting to be asked. Follow rule 5. The first line of the message says what changed; the body says why, and how it was tested.
9. **Content and tunables are data, in one place.**
   - Items, tiles, palettes, windows, screens and kinematics are data files under `game/assets/`, parsed into types in `game/crates/data/`. They are moving from JSON to RON: write new files in RON, and convert a JSON file when you edit it ([data](docs/spec/data.md#from-json-to-ron)).
   - A number that sets how the game plays, or how its text is laid out, is a field in `game/assets/config/params.ron`, parsed into `Params` (`game/crates/data/src/params.rs`) and handed down. Never write one as a literal in `sim`, `render` or `game`, or read it from a global. How to add one is in [data](docs/features/data.md#how-it-works).
   - To try a value without a rebuild, pass `--data DIR`, a folder with an edited copy of that file ([the params file](docs/spec/data.md#trying-other-values)).
   - What isn't free to change stays a constant: the canvas and `TILE_SIZE` in `game/crates/data/src/consts.rs`, and `TICK_TIME` in `game/crates/sim/src/step.rs`. So does a tool's own setting, beside its code. Never make a second copy.
   - Tests use `Params::for_tests()`, so tuning the game breaks none of them. Only a test about the game's own values uses `Params::embedded()`.
   - When you add a tunable, list it in the owning feature doc's **Config / tunables** table. One in the params file has no default there: the file has it.

## Checklist before committing

- [ ] Feature doc created or updated; its Files section is current
- [ ] `docs/README.md` index row exists
- [ ] CHANGELOG.md updated (if a player would notice)
- [ ] Only the intended files staged; the commit is one logical change
- [ ] `./scripts/check.sh` passes, and rule 7's command for this kind of change was run, or it is stated which didn't apply
- [ ] New content and tunables follow rule 9

## Conventions

- Commit directly to `master` unless asked otherwise. **The only remote is `origin`, the GitHub repo `soldierdonkey/soulrend-rust-edition`. Push only when the owner asks, and don't add other remotes.**
- The game is written in Rust. wgpu draws, and winit handles the window and input (decisions: Engine, Window and input). The Rust project is in `game/`: `game/Cargo.toml` is a virtual workspace, and each crate lives in `game/crates/<name>/`. The rules between crates are in [architecture](docs/spec/architecture.md#crate-graph), and `game/scripts/check-crate-graph.sh` checks them.
- **`data` and `sim` never depend on a graphics or window library, such as wgpu or winit.** That is what lets tests and headless tools run with no window.
- The textures from Faithful 32x are placeholders for development ([README.md](README.md#credits)).

### Where things go

| What | Where |
| --- | --- |
| Asset files (JSON or RON, PNG, the font), embedded in the binary | `game/assets/<namespace>/<type>/` |
| Serde types for assets, the registries, `Params`, `global_panic!`, shared constants | `game/crates/data/` |
| The world and its rules (scenes, tiles, movement, player, inventory) | `game/crates/sim/` |
| Textures, the font, and everything that draws without knowing the menus | `game/crates/render/` |
| The window, input, game states, menus, the main loop, the command line | `game/crates/game/` |
| Dev scripts | `game/scripts/` |
| The toolchain and dependency versions | `game/rust-toolchain.toml`, `[workspace.dependencies]` in `game/Cargo.toml` |

## Todos

The workflow is in [docs/todo/README.md](docs/todo/README.md), and the order is in [docs/roadmap.md](docs/roadmap.md).

- **When given just a todo's path:** first check whether the todo is fleshed out enough to complete: clear steps, decisions made, nothing left to ask. If it is, complete it. If not, run `/resolve` on it.
