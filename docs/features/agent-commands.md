# agent-commands

Contributor rules, and the Claude Code command and skills. `AGENTS.md` holds the rules, and `CLAUDE.md` imports it.

## Files

- `AGENTS.md`: documentation, testing and commit rules, plus conventions
- `CLAUDE.md`: `@AGENTS.md`, so Claude Code loads the same rules
- `.claude/commands/resolve.md`: `/resolve <plan file>`
- `.claude/skills/bulk-todo/SKILL.md`: `/bulk-todo <todo paths or slugs, or "all">`
- `.claude/skills/detailed-complete/SKILL.md`: `/detailed-complete <todo path or slug>`

## How it works

**`/resolve <plan file>`** settles a plan's open questions, most consequential first: detailed ones in chat with options and a recommendation, quick ones in a dialog. It writes each answer into the plan's `## Decisions`, updates the docs that mention the question, and commits them together. It never carries out the plan. Use it on `docs/decisions.md` or on a todo that isn't ready to start.

**`/bulk-todo <todos>`** clears several todos. The session orchestrates: one implementing sub-agent at a time, since they share the checkout and `game/target/`, with read-only research agents planning ahead of it.

**`/detailed-complete <todo>`** completes one todo, step by step, with a planner, an implementer and a reviewer for each step.

Both skills share a question policy: infer what the spec and code answer, defer the rest, and ask the owner in batches through the `/resolve` flow. What needs the owner's eyes goes into one in-game checklist at the end.

## Config / tunables

None.

## Tests

None yet.

## Changes

- 2026-12-24: rule 9 and the skills say that tunable numbers are in the params file ([data](data.md)).
- 2026-12-24: the skills say that the game prints its frame times, and that there is still no check for them.
- 2026-12-23: rule 7 has the asset check, `cargo run -- --check assets`.
- 2026-12-22: created. The rules, the command and the skills were adapted from *A Tally of Those Who Died*: the checks are this workspace's, and the skills read the headless tools' status before they rely on one.
- 2026-12-22: the skills run the checks from `game/`, where the workspace moved.
- 2026-12-22: the skills write new content as RON, now that the loader reads it.

## Gotchas

- The skills name the headless tools through the table in [headless-render](../spec/headless-render.md#status). Keep it current, or agents will miss a tool or assume one.
