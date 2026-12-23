# headless-render-screens

Save a menu screen as a PNG, with the mouse at a given place, so an agent that edits a screen's file or a tooltip can see it.

- **Feature:** `headless-render` (no doc yet: this todo's last step creates it from [the template](../_template.md), or adds to it)
- **Added:** 2026-12-22
- **Progress:** 1/9 (keep in sync with the row in [../TODO.md](../TODO.md))
- **Done when:** `cargo run -- --headless --screen soulrend:inventory --mouse 400,210 --out PATH` shows the inventory with the tooltip of the item there.

## Steps

- [x] Give widgets their mouse state from `Inputs` (position, down, released) rather than from macroquad, so a run can set it.
- [ ] Add `--screen KEY` and `--mouse X,Y`, in canvas pixels. An unknown key lists the closest ones and exits 2.
- [ ] Draw a screen over a new instance when it has inventory slots, which panic outside `InGame`, and alone when it doesn't.
- [ ] Add `--item SLOT=KEY`, repeatable, to fill slots, such as `--item hotbar:0=test:iron_axe`.
- [ ] Add `--click`, which releases the button there, carries out the actions, prints them, and then draws. It shows a swap or a button working.
- [ ] Add `--list-screens`, which needs no window.
- [ ] Tests: `--list-screens`, the bad command lines, and a click on a slot swapping it, which draws, so it needs a GPU or a software driver but no window.
- [ ] Mark it built in [the status table](../spec/headless-render.md#status).
- [ ] Update the feature doc and its Files section, the [feature map](../feature-map.md), the index in [../README.md](../README.md), and CHANGELOG.md if a player would notice.

## Files

- `game/crates/game/src/menu/widget.rs`, `game/crates/game/src/menu/screen.rs`, `game/crates/game/src/runtime.rs`
- `game/crates/game/src/args.rs`, `game/crates/game/src/headless.rs`

## Notes

- 2026-12-22: after [headless-render-frame](headless-render-frame.md). `test:iron_axe` has to parse first ([data-asset-check](data-asset-check.md)). At 400,210 the restructure's check showed the axe's tooltip.
