# general-headless-workflow

Make the headless tools part of how work is done here, once they exist. Each tool's own todo marks it built; this one makes using it the rule.

- **Feature:** `general`
- **Added:** 2026-12-22
- **Progress:** 0/7 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** rule 7 and both skills tell an agent exactly which command to run for which change, and CI runs the ones that need no display.

## Steps

- [ ] Rewrite the headless part of rule 7 in [AGENTS.md](../../AGENTS.md) as a table: the kind of change, and the command to run. An asset: `--check assets`. A rule: a test and a `--headless` run. Something drawn: `--out`, then read the PNG. A menu: `--screen`.
- [ ] Replace the "which tools exist" lines in the briefs of [bulk-todo](../../.claude/skills/bulk-todo/SKILL.md) and [detailed-complete](../../.claude/skills/detailed-complete/SKILL.md) with the commands.
- [ ] Add a script that runs every rule 7 check and says which failed.
- [ ] Add CI, if the owner wants it: the checks and a headless run on Linux. PNGs there need a software graphics driver, and so do the tests in `render` and `game` that draw ([the frame](../spec/headless-render.md#the-frame-planned)).
- [ ] Decide with the owner whether to keep reference PNGs and compare against them, or leave the look to a reader.
- [ ] Try it: give an agent a small change and only this repo's docs, and fix what it stumbles on.
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `AGENTS.md`, `.claude/skills/`, `docs/features/agent-commands.md`
- `game/scripts/check.sh` (new)
- `.github/workflows/` (new, if wanted)

## Notes

- 2026-12-22: last of the headless todos. Steps can be done early for the tools that exist.
