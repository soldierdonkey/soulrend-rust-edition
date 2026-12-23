# items

Item definitions, the player's inventory and tooltips. Behaviour is in the spec: [items](../spec/items.md).

## Files

- `crates/data/src/items.rs`: `ItemRegistryData` and `ItemType`
- `crates/data/src/items/affixes.rs`, `crates/data/src/items/armor.rs`, `crates/data/src/items/rarity.rs`, `crates/data/src/items/weapons.rs`: affixes, armour, rarity, and weapons with their moves
- `crates/sim/src/item.rs`: `Item`, one held item
- `crates/sim/src/player/inventory.rs`: `Inventory` and slot swaps
- `crates/game/src/tooltip.rs`: the tooltip's text and drawing
- `assets/test/items/`: the test items

## How it works

A held `Item` stores only its key and its own data; the name, sprite and type are looked up when it is drawn.

## Config / tunables

None.

## Tests

None yet.

## Changes

- 2026-12-22: moved into the workspace from the single crate, with behaviour unchanged.

## Gotchas

- `test:iron_axe` doesn't parse, so the inventory screen would panic on it ([data-asset-check](../todo/data-asset-check.md)).
- `swap_slots_safe` prints both slots on every swap.
