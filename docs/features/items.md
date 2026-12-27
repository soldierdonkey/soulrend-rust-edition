# items

Item definitions, the player's inventory and tooltips. Behaviour is in the spec: [items](../spec/items.md).

## Files

- `game/crates/data/src/items.rs`: `ItemRegistryData` and `ItemType`
- `game/crates/data/src/items/affixes.rs`, `game/crates/data/src/items/armor.rs`, `game/crates/data/src/items/rarity.rs`, `game/crates/data/src/items/weapons.rs`: affixes, armour, rarity, and weapons
- `game/crates/sim/src/item.rs`: `Item`, one held item
- `game/crates/sim/src/player/inventory.rs`: `Inventory`, slot swaps, the picked slot and the weapon in it
- `game/crates/sim/src/player.rs`, `game/crates/sim/src/player/tests.rs`: `Player::take_in_hand`, `swap_slots` and `set_slot`, which keep the hand in step with the slots, and their tests (they belong to [movement](movement.md))
- `game/crates/game/src/tooltip.rs`: the tooltip's text and drawing
- `game/assets/test/items/`: the test items

## How it works

A held `Item` stores only its key and its own data; the name, sprite and type are looked up when it is drawn.

`update_controls` puts the slot of a number key in `Actions::pick`, and `sim::step` calls `Player::take_in_hand`, which gives it to `Inventory::pick` and puts `Inventory::picked_weapon` in the creature's hand with `Creature::hold`. It does so in every tick, so nothing has to remember that a slot changed. During a [move](combat.md#how-it-works) both do nothing, and the first tick after it puts the hand right.

Between two ticks, whatever changes a slot of an instance goes through `Player::swap_slots` or `Player::set_slot`: a click in the inventory, a replay's swap and `--item`. They change the hand at once. Code that writes to `Player::inventory` itself leaves the hand wrong until the next tick.

A weapon in a creature's hand is an entry in `Creature::parts` ([kinematics](kinematics.md#how-it-works)). `draw_creature` draws it: `place_weapon` works out where its sprite goes and how far it turns from its `grip`, `tip` and `length`.

## Config / tunables

The values are in the file, and only there ([data](data.md#how-it-works)).

| Key | File | Effect |
| --- | --- | --- |
| `tooltip.max_width` | `game/assets/config/params.ron` | Where a tooltip's lines wrap |
| `weight_index` | a weapon's own file, such as `game/assets/test/items/iron_axe.ron` | How heavy it is: a heavier one is slower and hits harder ([moves](../spec/combat.md#moves)) |
| `length` | the same | How long it is from its grip to its tip, in blocks. It scales the sprite |
| `edge` | the same | Which stretch of it [hits](../spec/combat.md#hits) |

## Tests

`game/crates/sim/src/player/tests.rs` tests that `slots` has every slot, that each holds its own item, that a pick and a change to the picked slot change the hand, and that only a weapon is held. That a tooltip is moved to the nearest whole pixel is tested in [rendering](rendering.md#tests)'s `rich_text/tests.rs`. That the inventory screen draws the axe and its tooltip is tested in [main-loop](main-loop.md#tests)'s `frame/tests.rs`. That a weapon is drawn in the hand, the right way round, is tested in [kinematics](kinematics.md#tests)'s `parts/tests.rs` and `player/tests.rs`. That the hand turns with a weapon as soon as it takes it is tested there too. Picking a slot is tested in [main-loop](main-loop.md#tests)'s `controls/tests.rs`, `step/tests.rs` and `in_game/tests.rs`, and in a replay in [debug-tools](debug-tools.md#tests)'s `replay/tests.rs`. A picture of play with each of two slots picked is tested in `game/crates/game/tests/headless.rs`. Nothing else is tested yet.

## Changes

- 2026-12-26: added `test:iron_sword`. A new player has it in the second hotbar slot ([combat](combat.md#changes)).
- 2026-12-25: a weapon has an `edge`, the stretch that hits. The axe's starts 0.3 of the way to the tip.
- 2026-12-25: during a [move](combat.md#changes) a pick is dropped, and the hand keeps its weapon even if the slot is changed. Not checked in the running game.
- 2026-12-25: a weapon's `moveset` can be left out, and the axe's names a file that exists ([combat](combat.md#changes)). The unused `WeaponMoveset`, `WeaponMove` and `WeaponMoveData` are gone.
- 2026-12-25: a new player has the axe in the first hotbar slot, so it is in hand, and nothing in the head slot. Looked at in headless pictures: standing, walking and ducking, facing each way, and the inventory. In 20 headless runs, the positions and velocities were the same before and after. Not checked in the running game.
- 2026-12-25: the player holds the weapon in the picked hotbar slot. No slot of a new player's hotbar has one yet, so nothing is drawn differently: 47 headless pictures and runs were the same before and after, digests too.
- 2026-12-25: the keys 1 to 9 pick a hotbar slot, by the new `Actions::pick`. Nothing shows it yet: 47 headless pictures and runs were the same before and after, but for the digests, which cover the new field.
- 2026-12-25: a weapon has a `length`, a `grip` and a `tip`, and can be drawn in a creature's hand. Nothing puts one there in play yet. Looked at in a scratch copy, headless: the axe facing each way, with no pose and with one that sets everything. Its blade is on the leading side both ways.
- 2026-12-25: the tooltip's two functions are no longer on `Runtime`, and take what they draw ([menus](menus.md)). It looks the same.
- 2026-12-24: a tooltip's width is `tooltip.max_width` in [the params file](../spec/data.md#the-params-file). It is as wide as before.
- 2026-12-23: added `Inventory::slots`, from which `--item` takes the names of the slots ([headless-render](headless-render.md)).
- 2026-12-23: `ArmorSlot` can be written to a file, for [replays](debug-tools.md#replays).
- 2026-12-23: `swap_slots_safe` prints the two slots only in a frame of the debug printout, so a headless run's stdout has only its result ([headless-render](headless-render.md)).
- 2026-12-23: `test:iron_axe` has a weapon `sprite`, the same as the item's, so it parses. Its file is RON now.
- 2026-12-23: the tooltip is drawn at the whole pixel nearest to the mouse, by `draw_rich_text` ([rendering](rendering.md)).
- 2026-12-23: `draw_tooltip` takes the `Canvas` it draws on ([rendering](rendering.md)).
- 2026-12-22: `draw_tooltip` takes `Vec2` from `glam`, not through macroquad.
- 2026-12-22: `draw_tooltip` is given the mouse's position, from `Inputs` ([main-loop](main-loop.md)).
- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

None yet.
