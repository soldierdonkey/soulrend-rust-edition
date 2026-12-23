# <feature-name>

*Title is the kebab-case feature name, the same as the filename (rule 4 in [AGENTS.md](../../AGENTS.md)). Copy this file for a new spec file and keep all nine sections, in order. Write "None." for a section that is genuinely empty.*

## Summary

*What the system does, in two sentences.*

## Decisions

*Links to rows in [decisions](../decisions.md#decisions), never copies, for example "the Camera row in [decisions](../decisions.md#decisions)". One bullet per row.*

## Model

*The types and state the system owns. Name the crate each type lives in (crates are in the Workspace row of [decisions](../decisions.md#decisions)). Exact type and field names, in backticks.*

## Behaviour

*Rules, state machines and diagrams. Mermaid, only where there are three or more states or data crosses a thread or crate boundary; otherwise prose.*

## Interfaces

*What it reads and writes each tick, the events it sends and receives, and which thread it runs on.*

## Tunables

*The values that tune the system and where each lives (rule 9).*

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |

## Edge cases

*Odd inputs, failure paths and anything the rules above don't cover. Mark details nobody has chosen as "unspecified".*

## Deferred

*Open questions this system waits on, each as its Q-number linked to [open questions](../decisions.md#open-questions), for example "Q87". Mark the part that waits.*

## Rationale

*Why it works this way: the options considered and the reason, in a few sentences.*
