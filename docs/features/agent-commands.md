# agent-commands

Contributor rules, and the Claude Code command and skills. `AGENTS.md` holds the rules, and `CLAUDE.md` imports it.

## Files

- `AGENTS.md`: documentation, testing and commit rules, plus conventions
- `CLAUDE.md`: `@AGENTS.md`, so Claude Code loads the same rules
- `game/scripts/check.sh`: runs every rule 7 check, and says which failed
- `.github/workflows/checks.yml`: runs `check.sh --no-graphics` on Linux, for every push to `master`
- `game/Cargo.toml`: declares `no_graphics`, so that a misspelt mark is a warning
- `game/crates/render/src/gpu.rs`: opens no graphics device with `no_graphics`
- `.claude/commands/resolve.md`: `/resolve <plan file>`
- `.claude/skills/bulk-todo/SKILL.md`: `/bulk-todo <todo paths or slugs, or "all">`
- `.claude/skills/detailed-complete/SKILL.md`: `/detailed-complete <todo path or slug>`

## How it works

**`./scripts/check.sh`**, from `game/`, runs the checks in rule 7's first table one after another. It goes on after a failure, ends with `checks: ok` or, for example, `failed: lints formatting`, and exits 1 if any failed. A broken build makes the tests, the lints and the asset check fail too: read the first one named. A new check goes in the script and in the table.

**CI** is a GitHub Actions workflow that runs `./scripts/check.sh --no-graphics` on Linux for every push to `master`. It draws nothing, by the owner's choice while the game is early: no graphics driver is installed. `--no-graphics` builds with `--cfg no_graphics`, which does two things:

- It ignores the tests marked with `#[cfg_attr(no_graphics, ignore = "draws")]`. The mark is beside the test and there is no other list. Without the option, every test runs.
- `Gpu` refuses to open a device, on any machine. So a test that draws and isn't marked fails, and never passes by luck on a runner that has a driver.

So whoever adds a test that opens a graphics device marks it. To try what CI does, run it from `game/` with its own target folder, since it builds everything again: `CARGO_TARGET_DIR=target/no-graphics ./scripts/check.sh --no-graphics`. To add drawing to CI later, install a driver there and drop the option.

**`/resolve <plan file>`** settles a plan's open questions, most consequential first: detailed ones in chat with options and a recommendation, quick ones in a dialog. It writes each answer into the plan's `## Decisions`, updates the docs that mention the question, and commits them together. It never carries out the plan. Use it on `docs/decisions.md` or on a todo that isn't ready to start.

**`/bulk-todo <todos>`** clears several todos. The session orchestrates: one implementing sub-agent at a time, since they share the checkout and `game/target/`, with read-only research agents planning ahead of it.

**`/detailed-complete <todo>`** completes one todo, step by step, with a planner, an implementer and a reviewer for each step.

Both skills share a question policy: infer what the spec and code answer, defer the rest, and ask the owner in batches through the `/resolve` flow. What needs the owner's eyes goes into one in-game checklist at the end.

## Config / tunables

None.

## Tests

- By hand, for `check.sh`, in a scratch copy of `game/`: an unused import and a badly spaced line gave `failed: lints formatting`, with the later checks still run, and an asset file that doesn't parse gave `failed: tests assets`. Both exited 1. As the repo is, it ends with `checks: ok` and exits 0, started from `game/` and from the repo root.
- By hand, for CI, on macOS, in a scratch copy whose `Gpu` never opens a device: `check.sh --no-graphics` passed, and each of the 81 marked tests failed when run, so none is left out without a reason. With one mark removed and one misspelt, it gave `failed: tests lints`.
- By hand: the workspace and its tests pass clippy for `x86_64-unknown-linux-gnu`, from macOS. That links and runs nothing.
- By hand, for the rules: an agent given only this repo's docs converted the main menu's file from JSON to RON (`cfe2fe3`). It found the commands in rule 7, opened no window, compared 16 pictures and the printed actions, ran `check.sh`, and made one commit with the right prefix. What it stumbled on was how RON is written, the steps of a conversion and which files are left, all now in [data](../spec/data.md#from-json-to-ron), and that rule 7 didn't say to compare what `--click` prints. No agent has tried the docs since those fixes.
- The CI workflow passed on its first run, at `71361d2`, in about two minutes: 283 tests on Linux, with the 83 that draw left out. Nothing has been drawn on Linux since the move to wgpu, and the game hasn't been opened there.

## Changes

- 2026-12-24: `general-headless-workflow` is finished: rule 7, both skills and CI use the headless tools. The owner chose CI on every push to `master`, with nothing that draws until the game has settled, and a reader for the pictures, with no reference PNGs kept for now.
- 2026-12-24: rule 7 says to compare what `--click` prints, as well as the pictures. A trial of the docs found that missing ([Tests](#tests)).
- 2026-12-24: the skills copy rule 7's two tables into their brief, in place of finding out which headless tools exist, and their agents run `check.sh` and the command for the kind of change.
- 2026-12-24: rule 7 has a table of the command to run for each kind of change, in place of a paragraph for each headless tool.
- 2026-12-24: added the CI workflow, `check.sh --no-graphics`, and the mark on the tests that draw. `the_numbers_are_the_ticks` in `render` no longer opens a graphics device, which it didn't need.
- 2026-12-24: added `check.sh`, which runs every rule 7 check. The lints fail on a warning (`-D warnings`): plain `cargo clippy` exits 0 when it finds one. The tests go on after a crate that fails (`--no-fail-fast`).
- 2026-12-24: rule 9 and the skills say that tunable numbers are in the params file ([data](data.md)).
- 2026-12-24: the skills say that the game prints its frame times, and that there is still no check for them.
- 2026-12-23: rule 7 has the asset check, `cargo run -- --check assets`.
- 2026-12-22: created. The rules, the command and the skills were adapted from *A Tally of Those Who Died*: the checks are this workspace's, and the skills read the headless tools' status before they rely on one.
- 2026-12-22: the skills run the checks from `game/`, where the workspace moved.
- 2026-12-22: the skills write new content as RON, now that the loader reads it.

## Gotchas

- The skills hand on the tables of rule 7, so an agent knows a headless tool only if a row there names it. A new option needs a row, or a word in one, as well as its place in `USAGE` and in [the status table](../spec/headless-render.md#status).
