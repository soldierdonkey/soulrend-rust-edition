---
name: bulk-todo
description: Orchestrate a list of todos from docs/todo/ together - one implementing sub-agent at a time, read-only research agents in parallel, user questions asked in batches. Use when the user types /bulk-todo or asks to clear several todos at once.
argument-hint: <todo paths or slugs, or "all">
---

# /bulk-todo

You are the orchestrator for a batch of todos in this repo. You plan, delegate and collect questions. You don't implement todos yourself. Instead you spawn sub-agents with the Agent tool: `subagent_type: "general-purpose"`, `model: "opus"`, `effort: "medium"`. Never use `subagent_type: "fork"`: a fork copies your whole context and ignores the effort setting.

Todos: `$ARGUMENTS`

Each entry is a todo file path (`docs/todo/<feature>-<slug>.md`) or a bare slug. `all` (or nothing) means every file in `docs/todo/` except `README.md` and `_template.md`. If an entry matches no file, say so and leave it out.

## 1. Orient (yourself, before spawning anything)

Read, in this order:

- `AGENTS.md`: the repo rules. Every sub-agent must follow it.
- `docs/feature-map.md` and `docs/README.md` (terms and feature index).
- `docs/decisions.md`, for settled decisions and open questions.
- `docs/todo/README.md` (the workflow) and `docs/TODO.md` (the index).
- Every todo file in the batch, and any todo outside it that a batch todo links to or shares files with. Skim the spec sections and feature docs each one links.
- `.claude/commands/resolve.md`: how questions are put to the user.

Then run `git status --short` and note every pre-existing change. Agents must leave those alone. Run `pgrep -fl 'target/(debug|release)/game'` and note any game already running. Agents must not kill it.

## 2. Write the shared brief

Write `<scratchpad>/bulk-todo/common.md`. Every agent prompt points to it, which keeps the prompts short and consistent. It holds:

- The repo rules in brief, and a pointer to `AGENTS.md` and `docs/todo/README.md` as the authority.
- The pre-existing working-tree changes to leave alone.
- Environment facts that agents would otherwise rediscover:
  - Both tables of rule 7 in `AGENTS.md`, verbatim: the checks, which `./scripts/check.sh` runs together, and the command to run for each kind of change. All of them run from `game/`.
  - Give `--out` a path under the scratchpad, one folder per agent, so that runs don't overwrite each other. What a command can't show, such as how the game feels, goes to the owner's in-game checklist.
  - With neither `--headless` nor `--check`, the game opens fullscreen on the owner's display. Agents never run it that way unasked. When an agent adds or changes an option, it runs the `args` unit tests before the binary: a parser bug could open the window.
  - The game prints its frame times when its window closes, and there is a target for them (`docs/spec/debug-tools.md`, The target). Measuring opens the window, so sub-agents don't do it: they say in the report that it wasn't measured, and don't invent figures. For a change to what is ticked or drawn every frame, the orchestrator asks the owner before each run.
  - Content goes in `game/assets/` as RON; a JSON file is converted when it is edited. Tunable numbers are in `game/assets/config/params.ron`, never literals in the code (rule 9 of AGENTS.md).
- Cross-todo decisions you make: shared paths, shared code (for example one data struct or one sim system several todos extend), and the order todos land in.
- The user's answers that bear on more than one todo. Append them as they arrive.
- The question policy and report format below, verbatim.

Update `common.md` whenever a fact changes. Agents read it fresh when they start.

## 3. Rank the batch

Order the queue by:

1. **Dependencies.** A todo that others build on goes first. Look for links between todo files and for shared files and features.
2. **Readiness.** A filled-in Decisions table and clear steps go before "method undecided" or open questions. A todo that isn't ready gets a planner (step 4) instead of an implementer. Nothing that depends on an open question in `docs/decisions.md` is built (AGENTS.md).
3. **Roadmap order.** Follow the order in `docs/roadmap.md`. Among the rest, bugs and broken behaviour go before polish.

Show the queue as a short numbered list, one line each with the reason. Then start without waiting for approval.

## 4. Run the agents

### One implementing agent at a time

Implementers share one git checkout on `master` and one `game/target/` directory, and concurrent `cargo` builds block on its lock. Don't use worktrees: each would rebuild the workspace from scratch. Run implementers in the foreground or background, but never two at once.

Give each implementer a self-contained prompt (it doesn't see this conversation):

- The todo file path.
- "Read `<scratchpad>/bulk-todo/common.md` first, and any plan file named here."
- An instruction to follow `AGENTS.md` and `docs/todo/README.md` to the letter:
  - tick steps as they land, and update Progress in `docs/TODO.md`;
  - update the feature doc and its Files section, `docs/feature-map.md` and the `docs/README.md` index when files or features are added;
  - list new tunables in the feature doc's Config / tunables table;
  - update `CHANGELOG.md` for player-visible changes;
  - run `./scripts/check.sh` before each commit; run rule 7's command for the kind of change, and look at what it gives; add a line to the owner's in-game checklist for what it can't show;
  - commit each working step with the feature-name prefix, staging only its own files (`git add <paths>`, never `-A`);
  - never push.
- The answers and plan from step 5 that apply to this todo.
- An instruction to stop every process it started before it reports, and only those.

### Read-only research agents, in parallel

While an implementer runs, spawn read-only agents for the next todos in the queue. They study the code and prepare a plan with inferred decisions and open questions. To prevent collisions, every research prompt says:

- Edit nothing in the repo. No commits, no `git stash`, no `git checkout`, no builds, no `cargo` commands that write to `game/target/`.
- Write only to your own file, `<scratchpad>/bulk-todo/plans/<todo-slug>.md`.
- The implementer may be changing files right now. Read them, but plan against what the todo intends, and name any file you expect the implementer to touch.

Use one research agent per todo, up to about 3 at a time. When a plan comes back, move its open questions into the question queue (step 5). Then hand the plan file to the implementer as the starting point.

### Question policy (pass to every agent, verbatim)

> Do not ask the user anything and do not stop at the first open question. For each open point:
> 1. **Infer first.** Look for the answer in the spec (`docs/spec/`), `docs/decisions.md`, the todo's Decisions and the feature docs. Then look for a similar structure already in the code and copy its pattern: how an existing crate registers and loads data, how an existing system or menu is built, how existing tests are written, how existing feature docs are worded. Keep current values unless the todo says to change them. When you infer, write the decision into the todo's Decisions table (or Notes) as `Inferred: <decision> (mirrors <path>)` so the user can review and reverse it. (Research agents: write it in your plan file instead.)
> 2. **Defer only what you can't infer.** Defer genuine design choices: tuning values with no precedent in the spec, the code or the assets, player-facing behaviour the spec leaves open, anything that contradicts a settled decision, and anything costly to reverse. Defer anything that needs the owner's hands or eyes: judging look and feel in the running game. Defer anything outside this repo, such as adding a new crate dependency. Add each one to an `## Open questions` section in the todo file (research agents: in your plan file) with what is undecided, 2–4 options, your recommendation and why, and which steps it blocks.
> 3. **Keep going around it.** Finish and commit every step that doesn't depend on a deferred question. Where a step is blocked, build the parts that don't depend on the answer, with your recommended value as an asset field or a named constant if that makes a later change cheap. Leave the step unticked.
> 4. If a check fails for reasons outside your change, or a check doesn't exist yet, say so in the report rather than skipping it silently.

### Report format (every agent ends with this)

> - Steps done (with commit hashes) and steps left, with what blocks each.
> - Each rule 7 check, pass or fail, and any that didn't apply; the headless commands run, and what they showed; frame-time figures, or that no check exists.
> - Inferred decisions, one line each, with the file each mirrors.
> - Deferred questions, each with options and a recommendation, tagged `detailed` (architecture, scope, data format, tuning with no precedent) or `quick` (names, defaults, wording, file locations).
> - Anything the owner must check in the running game, as checklist lines.
> - Facts later agents should know (add them to `common.md`).

After each report, run `git status --short` and `git log --oneline` to confirm what the agent claimed. Check that nothing outside its files changed, the pre-existing changes are untouched, and no process it started is left (`pgrep -fl 'target/(debug|release)/game'`). Then start the next implementer.

## 5. Collect questions; ask only in batches

Keep a running question queue from reports and plans. Each question also stays in its todo's `## Open questions` or in its plan file. Don't interrupt the user for each question. Move on to the next todo instead.

Ask only when one of these holds:

- the queue holds about 10 or more questions;
- every remaining todo is blocked on a question or on the user;
- no other work is left.

When you ask, follow `.claude/commands/resolve.md`:

- Sort the whole batch, most consequential first, and show it as a numbered list.
- Ask detailed questions in chat one at a time, with options, pros and cons, and a recommendation.
- Batch quick questions up to 4 per `AskUserQuestion` dialog, with the recommended option first.
- Also list the inferred decisions made since the last batch, in one short block, so the user can overturn any of them.

After the user answers:

1. Write each answer into the matching todo's Decisions table and remove it from Open questions. If an answer settles or changes a spec point, update the spec section too.
2. Commit only those files, one commit per todo: `<feature-name>: settle open questions` (`general` for milestones).
3. Add answers that span todos to `common.md`.
4. Resume the blocked todos with a fresh implementer that has the answers in its prompt.

## 6. Finish

Stop when every todo in the batch is finished or blocked only on the user. A todo is finished when all its steps are ticked. Its closing commit records the outcome in the feature doc's Changes section, removes the `docs/TODO.md` row and deletes the todo file, and for a milestone marks it done in `docs/roadmap.md`, per `docs/todo/README.md`. When a todo file is deleted, fix any links to it in other docs: name the slug in backticks, or link the feature doc instead.

End with a summary:

- todos finished;
- todos blocked, and on what;
- the final question batch, if any;
- one in-game checklist, grouped so the owner can run it in one session, with the command to start each (`cargo run`, from `game/`).

When the user reports the checklist results, close each todo that passed (one commit each, `<feature>: close the <slug> todo`), and spawn an implementer for any that failed.
