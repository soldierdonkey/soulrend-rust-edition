# headless-render-screens

Save a menu screen as a PNG, with the mouse at a given place, so an agent that edits a screen's file or a tooltip can see it.

- **Feature:** `headless-render` ([doc](../features/headless-render.md))
- **Added:** 2026-12-22
- **Progress:** 9/10 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --screen soulrend:inventory --mouse 400,210 --out PATH` shows the inventory with the tooltip of the item there.

## Decisions

Settled on 2026-12-23. Change them here if the plan changes.

| Topic | Decision |
| --- | --- |
| A button's pressed look | `--press` holds the button down at `--mouse`, so it can be saved |
| Other options | Inferred: `--screen` can't go with `--ticks`, `--every`, `--hold`, `--camera`, `--test-scene` or `--script`, since it is over a new instance and runs no tick (mirrors `--script` with `--test-scene` in `Args::check_together`). Allowing one later breaks nothing |
| Unknown keys | Inferred: found by `Args::check_keys` after the assets are parsed, and still exit code 2 with the usage (mirrors an unknown `--test-scene`) |
| The mouse | Inferred: a point off the canvas is an error, and without `--mouse` it is at 0,0 (mirrors `InputState`, whose mouse starts there) |
| `--press` with `--click` | Inferred: an error, since one holds the button and the other lets go of it (mirrors opposite directions in `--hold`) |
| What a click prints | Inferred: one line, a RON list of every action, the tooltip's included (mirrors the state dump, and `render_screen`'s return value) |
| A click that leaves the screen | Inferred: the picture is of the next state (mirrors the frame after a click in the window) |
| Slot names | Inferred: `armor:head`, `hotbar:0`, `inventory:0` and `mouse` (mirrors the step's `hotbar:0`, and `SlotBinding`). The same slot twice: the last one wins, as for every option |
| "Has inventory slots" | Inferred: a button whose action uses the inventory counts too, since it panics outside `InGame` as well (mirrors `process_ui_action`) |

## Steps

- [x] Give widgets their mouse state from `Inputs` (position, down, released) rather than from macroquad, so a run can set it.
- [x] Add `--screen KEY` and `--mouse X,Y`, in canvas pixels. An unknown key lists the closest ones and exits 2.
- [x] Draw a screen over a new instance when it has inventory slots, which panic outside `InGame`, and alone when it doesn't.
- [x] Add `--item SLOT=KEY`, repeatable, to fill slots, such as `--item hotbar:0=test:iron_axe`.
- [x] Add `--click`, which releases the button there, carries out the actions, prints them, and then draws. It shows a swap or a button working.
- [x] Add `--press`, which holds the button down at `--mouse` and draws, so the pressed look can be saved.
- [x] Add `--list-screens`, which needs no window.
- [x] Tests: `--list-screens`, the bad command lines, and a click on a slot swapping it, which draws, so it needs a GPU or a software driver but no window.
- [x] Mark it built in [the status table](../spec/headless-render.md#status).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/menu/widget.rs`, `game/crates/game/src/menu/screen.rs`, `game/crates/game/src/runtime.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`

## Notes

- 2026-12-22: after [headless-render-frame](headless-render-frame.md). `test:iron_axe` parses since 2026-12-23. At 400,210 the restructure's check showed the axe's tooltip.
