# general-headless-workflow

Make the headless tools part of how work is done here, once they exist. Each tool's own todo marks it built; this one makes using it the rule.

- **Feature:** `general`
- **Added:** 2026-12-22
- **Progress:** 6/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** rule 7 and both skills tell an agent exactly which command to run for which change, and CI runs the ones that need no display.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| CI | On every push to `master`, with minimal checks: nothing that renders, so no graphics driver is installed and the tests that draw don't run there. The owner decides when to add rendering, once the game has settled |
| The look | Left to a reader for now: whoever changes something drawn saves a PNG, reads it and says what it showed. No reference PNGs are kept |

## Steps

- [x] Rewrite the headless part of rule 7 in [AGENTS.md](../../AGENTS.md) as a table: the kind of change, and the command to run. An asset: `--check assets`. A rule: a test and a `--headless` run. Something drawn: `--out`, then read the PNG. A menu: `--screen`.
- [x] Replace the "which tools exist" lines in the briefs of [bulk-todo](../../.claude/skills/bulk-todo/SKILL.md) and [detailed-complete](../../.claude/skills/detailed-complete/SKILL.md) with the commands.
- [x] Add a script that runs every rule 7 check and says which failed.
- [ ] Add CI, as in the CI row above: a GitHub Actions workflow on Linux, on every push to `master`, that runs the checks that draw nothing. It can't be proven until the owner asks for a push and a run passes.
- [x] Decide with the owner whether to keep reference PNGs and compare against them, or leave the look to a reader: a reader, for now (The look, above).
- [x] Try it: give an agent a small change and only this repo's docs, and fix what it stumbles on.
- [x] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

Only the CI step is left. It needs the owner to ask for a push, and then a run that passes.

## Files

- `AGENTS.md`, `.claude/skills/`, `docs/features/agent-commands.md`
- `game/scripts/check.sh` (new)
- `.github/workflows/` (new)

## Notes

- 2026-12-22: last of the headless todos. Steps can be done early for the tools that are built.
- 2026-12-23: CI. Considered every push, by hand only, and none. The owner chose every push, kept minimal, because the game is early in development and many things will change.
- 2026-12-23: The look. Considered a reader, and approved PNGs in the repo compared locally. The owner chose a reader for now. PNGs can be added later with the same commands.
- 2026-12-24: Inferred: `check.sh` moves to `game/` itself, goes on after a failure and exits 1 (mirrors `game/scripts/check-crate-graph.sh`).
- 2026-12-24: Inferred: the lints run with `-D warnings`, in the script and in rule 7 (mirrors rule 7: "Lints, no warnings").
- 2026-12-24: CI. The workflow is written, but its step stays open until the owner asks for a push and the run passes. What was tried here is in [agent-commands](../features/agent-commands.md#tests). A first run could still fail on linking on Linux, on a test that expects an exact number (`sin` and `acos` can differ there in the last digit), or on the 30 minute limit.
- 2026-12-24: Inferred: the tests that draw have a mark beside them, not a list of names in the script or the workflow (mirrors `#[ignore]`, and rule 4: each fact in one place).
- 2026-12-24: Inferred: each command in rule 7's table is whole and runs as it stands (mirrors the todo's Done when: "exactly which command to run"). The one for the frame time hasn't been run, since it opens the window.
- 2026-12-24: Inferred: the commands are in `AGENTS.md` only, and the skills copy them into the brief (mirrors rule 4: each fact in one place).
- 2026-12-24: Inferred: no cache, no path filter and no button in the workflow (mirrors the CI row above: every push, minimal).
- 2026-12-24: Inferred: `check.sh` and the CI workflow belong to `agent-commands` (mirrors this todo's Files list).
- 2026-12-24: Try it. The change was the main menu's file, from JSON to RON. What the agent did and stumbled on is in [agent-commands](../features/agent-commands.md#tests).
