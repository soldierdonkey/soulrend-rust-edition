---
name: detailed-complete
description: Complete one todo from docs/todo/ step by step, in order. Each step goes to fresh sub-agents, one at a time - a read-only planner, an implementer and a read-only reviewer - and the user is asked questions in batches. Use when the user types /detailed-complete or asks to complete one todo thoroughly with sub-agents.
argument-hint: <todo path or slug>
---

# /detailed-complete

You are the orchestrator for one todo in this repo. You plan the order, write the briefs, check each agent's work and collect questions. You don't implement steps yourself. You spawn sub-agents with the Agent tool: `subagent_type: "general-purpose"`, `model: "opus"`, `effort: "high"`. Never use `subagent_type: "fork"`: a fork copies your whole context and ignores the effort setting.

Todo: `$ARGUMENTS`

The argument is a todo file path (`docs/todo/<feature-name>-<slug>.md`) or a slug. A slug matches a file whose name is the slug or ends in `-<slug>.md` (for a file `docs/todo/<feature-name>-new-thing.md`, `new-thing` finds it). If nothing matches, or more than one file does, ask which todo, offering the files in `docs/todo/` (except `README.md` and `_template.md`). Take exactly one todo; for several, point the user to `/bulk-todo`.

**Sequential means sequential.** Steps run in the order the todo lists them, and only one agent runs at a time, research included. Step N+1 doesn't start until step N is committed and reviewed, or is blocked and later steps don't depend on it (step 3).

## 1. Orient (yourself, before spawning anything)

Read, in this order:

- `AGENTS.md`: the repo rules. Every sub-agent must follow them.
- `docs/feature-map.md` and `docs/README.md` (terms and feature index).
- `docs/todo/README.md` (the workflow) and `docs/TODO.md` (the index).
- `docs/decisions.md`, for settled decisions and open questions.
- The todo file, in full. Then every spec section and feature doc it links, skimmed enough to know which system each step touches.
- `.claude/commands/resolve.md`: how questions are put to the user.

Then:

- Run `git status --short` and note every pre-existing change. Agents must leave those alone.
- Run `pgrep -fl 'target/(debug|release)/game'` and note any game already running. Agents must not kill it.

**Readiness.** If the todo's `## Open questions` has items that block its steps, or it depends on an open question in `docs/decisions.md` (AGENTS.md says not to build on one), run `/resolve` on the todo first, yourself, with the user, as AGENTS.md's Todos section says. Questions marked deferred to a later milestone don't block. Then continue.

## 2. Write the shared brief

Write `<scratchpad>/detailed-complete/<todo-slug>/common.md`. Every agent prompt points to it, which keeps the prompts short and consistent. It holds:

- The todo path, its **Done when** line, and the full step list with each step's number.
- The repo rules in brief, with `AGENTS.md` and `docs/todo/README.md` named as the authority. In particular: content lives in `game/assets/` and shared sizes in one file (rule 9), docs and CHANGELOG go in the same commit as the change, one logical change per commit with the feature-name prefix, `git add <paths>` only, commit on `master`, never push.
- The pre-existing working-tree changes and running processes to leave alone.
- Environment facts agents would otherwise rediscover:
  - Both tables of rule 7 in `AGENTS.md`, verbatim: the checks, which `./scripts/check.sh` runs together, and the command to run for each kind of change. All of them run from `game/`.
  - Give `--out` a path under the scratchpad, one folder per agent, so that runs don't overwrite each other. What a command can't show, such as how the game feels, goes to the owner's in-game checklist.
  - With neither `--headless` nor `--check`, the game opens fullscreen on the owner's display. Agents never run it that way unasked. When an agent adds or changes an option, it runs the `args` unit tests before the binary: a parser bug could open the window.
  - The game prints its frame times when its window closes, and there is a target for them (`docs/spec/debug-tools.md`, The target). Measuring opens the window, so sub-agents don't do it: they say in the report that it wasn't measured, and don't invent figures. For a change to what is ticked or drawn every frame, the orchestrator asks the owner before each run.
  - Content goes in `game/assets/` as RON; a JSON file is converted when it is edited. Tunable numbers are in `game/assets/config/params.ron`, never literals in the code (rule 9 of AGENTS.md).
- The todo's Decisions table in short, and the decisions you or the user make during the run. Append them as they arrive.
- The question policy and report formats below, verbatim.

Update `common.md` whenever a fact changes. Agents read it fresh when they start.

## 3. Order the steps

Take the unticked steps in the order the todo lists them. That order is the plan; don't reorder it. Two exceptions, each stated to the user with the reason:

- **Grouping.** Two adjacent steps so tightly coupled that neither builds or tests alone may go to one implementer as a group. Each still gets its own commit and its own tick.
- **Hands-on steps.** "Checked in the running game" and anything needing the owner's eyes go to the in-game checklist (step 6) instead of an implementer. Agents still do the parts they can: tests, and rule 7's headless commands.

Show the queue as a short numbered list, one line per step or group: what it is, and planner + implementer + reviewer, or checklist. Then start without waiting for approval.

## 4. Run each step: plan, implement, review

For each item in the queue, run these three agents one after another. Each prompt is self-contained (agents don't see this conversation) and starts with: "Read `<scratchpad>/detailed-complete/<todo-slug>/common.md` first."

### a. Planner (read-only)

Give it the step's number and text. It:

- reads the spec sections, feature docs and code the step touches;
- writes `<scratchpad>/detailed-complete/<todo-slug>/plans/step-<N>.md`: files to change and create, types and functions, asset fields and tunables to add (with the feature doc's Config / tunables rows), tests to write, the commits it expects, how to check the result (which tests, and the exact headless commands, from rule 7), and inferred decisions and open questions under the question policy;
- edits nothing in the repo: no commits, no `git stash`, no `git checkout`, no builds, no `cargo` commands that write to `game/target/`. It writes only its plan file.

If the plan comes back with a question that blocks the whole step, queue it (step 5) and go to the next step that doesn't depend on it. If later steps all depend on it, ask now.

### b. Implementer

Give it the step, the plan file path, and the answers that apply. It must:

- follow `AGENTS.md` and `docs/todo/README.md` to the letter: tick the step in the todo file and update Progress in the todo and in `docs/TODO.md` in the same commit; update the feature doc and its Files section, `docs/feature-map.md` and the `docs/README.md` index when files or features are added; add a CHANGELOG line for anything a player would notice; list new tunables in the Config / tunables table;
- run `./scripts/check.sh` before each commit; run rule 7's command for the kind of change, and look at what it gives; report an in-game checklist line for what it can't show;
- commit each working piece with the feature-name prefix, staging only its own files, with the body saying why and how it was tested;
- update the plan file if it departs from it, with the reason;
- stop every process it started before it reports, and only those.

### c. Reviewer (read-only)

Give it the step, the plan file, and the commit range the implementer reported. It checks the diff against the step text, the spec sections it links, the todo's Decisions and the plan, and against `AGENTS.md`: docs and Files sections current, rule 9 followed, CHANGELOG, tick and Progress in sync, one logical change per commit. It may run `./scripts/check.sh` and rule 7's headless commands (with output under the scratchpad) but edits nothing in the repo and commits nothing. It writes `<scratchpad>/detailed-complete/<todo-slug>/reviews/step-<N>.md` and reports findings ranked most severe first, each with file and line, and a verdict: `pass`, or `fix` with the list.

If the verdict is `fix`, spawn a fresh implementer with the review file to fix exactly those findings, then review again. After two fix rounds, stop and put what's left to the user.

### After each step

Run `git status --short` and `git log --oneline` to confirm what the agents claimed: the step is ticked, nothing outside its files changed, the pre-existing changes are untouched, and no process an agent started is left (`pgrep -fl 'target/(debug|release)/game'`). Add any facts the reports raise to `common.md`. Then start the next step.

### Question policy (pass to every agent, verbatim)

> Do not ask the user anything and do not stop at the first open question. For each open point:
> 1. **Infer first.** Look for the answer in the spec (`docs/spec/`), `docs/decisions.md`, the todo's Decisions and the feature docs. Then look for a similar structure already in the code and copy its pattern: how an existing crate registers and loads data, how an existing system or menu is built, how existing tests are written, how existing feature docs are worded. Keep current values unless the step says to change them. When you infer, write the decision into the todo's Notes as `Inferred: <decision> (mirrors <path>)` so the user can review and reverse it. (Planners and reviewers: write it in your own file instead.)
> 2. **Defer only what you can't infer.** Defer genuine design choices: tuning values with no precedent in the spec, the code or the assets, player-facing behaviour the spec leaves open, anything that contradicts a settled decision, and anything costly to reverse. Defer anything that needs the owner's hands or eyes: judging look and feel in the running game. Add each to the todo's `## Open questions` (planners and reviewers: your own file) with what is undecided, 2–4 options, your recommendation and why, and which steps it blocks.
> 3. **Keep going around it.** Finish and commit every part that doesn't depend on a deferred question. Where a part is blocked, build what doesn't depend on the answer, with your recommended value as an asset field or a named constant if that makes a later change cheap. Leave the step unticked.
> 4. If a check fails for reasons outside your change, or a check doesn't exist yet, say so in the report rather than skipping it silently.

### Report formats (every agent ends with its own)

> **Planner:** the plan file path; the expected commits; inferred decisions, one line each, with the file each mirrors; open questions, each tagged `detailed` (architecture, scope, data format, tuning with no precedent) or `quick` (names, defaults, wording, file locations), with options and a recommendation.
>
> **Implementer:** commits made (hashes and first lines); whether the step is ticked, and if not, what blocks it; each rule 7 check, pass or fail, and any that didn't apply; the headless commands run, and what they showed; frame-time figures, or that no check exists; inferred decisions; deferred questions, tagged as above; anything the owner must check in the running game, as checklist lines; facts later agents should know.
>
> **Reviewer:** verdict (`pass` or `fix`); findings, most severe first, with file and line; checks run and their results.

## 5. Collect questions; ask only in batches

Keep a running question queue from plans, reports and reviews. Each question also stays in the todo's `## Open questions` or in the agent's file. Don't interrupt the user for each one: move on to the next step that doesn't depend on it.

Ask only when one of these holds:

- the queue holds about 10 or more questions;
- the next step in order is blocked on a question and no later step can go ahead;
- every remaining step is done or blocked.

When you ask, follow `.claude/commands/resolve.md`:

- Sort the batch, most consequential first, and show it as a numbered list.
- Ask detailed questions in chat one at a time, with options, pros and cons, and a recommendation.
- Batch quick questions up to 4 per `AskUserQuestion` dialog, with the recommended option first.
- Also list the inferred decisions made since the last batch, in one short block, so the user can overturn any of them.

After the user answers:

1. Write each answer into the todo's Decisions table and remove it from Open questions. If an answer settles or changes a spec point, update the spec section too.
2. Commit only those files: `<feature-name>: settle open questions` (the todo's feature name, `general` for milestones).
3. Add the answers to `common.md`.
4. If an answer overturns an inferred decision already built, queue a fix step for it, run right after the step in progress.
5. Resume the blocked steps in order, each with a fresh planner.

## 6. Finish

Stop when every step is ticked or blocked only on the owner. If only owner checks are left, end with a summary:

- steps done, with their commits;
- steps blocked, and on what;
- the final question batch, if any;
- one in-game checklist for the remaining hands-on steps, in an order the owner can run in one session, with the command to start each (`cargo run`, from `game/`).

When the owner reports the results, tick the steps that passed. For one that failed, run a fresh planner, implementer and reviewer on the failure. When every step is ticked, close the todo per `docs/todo/README.md` in one commit: the outcome in each affected feature doc's Changes section and in CHANGELOG.md if a player would notice it; the `docs/TODO.md` row removed and the todo file deleted; for a milestone, the roadmap marked done. Fix any links to the deleted todo file in other docs: name the slug in backticks, or link the feature doc instead. Use `<feature-name>: close the <slug> todo`.
