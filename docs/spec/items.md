# items

## Summary

Items are defined by data files and held in the player's inventory by key. An item's tooltip is written from its registry entry.

## Decisions

- The Content row in [decisions](../decisions.md#decisions).
- The Inventory row in [decisions](../decisions.md#decisions).
- The Weapon in hand row in [decisions](../decisions.md#decisions).

## Model

- **`ItemRegistryData`** (`data`): `name`, `sprite`, optional `integrated_sprite`, `item_type`, `rarity`, `palette`.
- **`ItemType`** (`data`): `Weapon(WeaponType)`, `Armor(ArmorType)` or `Material`.
- **`WeaponType`** (`data`): `sprite`, `weight_index`, an optional `moveset` ([combat](combat.md#moves)), and `length`, `grip` and `tip` ([its sprite](#a-weapons-sprite)). Damage and attack speed come from the weight: 0.5 is a dagger, 1 a sword, 2 a hammer, and damage times speed stays 1.
- **`Rarity`** (`data`): `Common` to `Esoteric` in order, and `Exotic` outside it.
- **`Item`** (`sim`): one held item: its `id` (the key) and `ItemData`.
- **`Inventory`** (`sim`): below. **`SlotBinding`** (`data`) names a slot: `Armor`, `Hotbar`, `Inventory` or `Mouse`.

## Behaviour

### The inventory

Nine hotbar slots, 18 inventory slots, four armour slots (head, chest, legs, feet) and `mouse_slot`, what the pointer is carrying. `Inventory::slots` lists every slot. `swap_slots_safe` exchanges two slots; a click on a slot swaps it with the mouse slot. Any item fits any slot, armour slots included.

### The weapon in hand

The keys 1 to 9 pick a hotbar slot, `Inventory::hotbar_selected`. A pick is a press in `Actions` ([movement](movement.md#model)), so [replays](debug-tools.md#replays) have it, and it stays until another. Of two of the keys pressed in one frame the lower number counts, and of two pressed in two frames before a tick the later one.

If the item in the picked slot is a weapon, the creature holds it: it is the creature's `ArmPair::weapon`, as a `HeldWeapon::OneHand`. With an empty slot or any other item the hand is empty, and there is nothing to swing. The hand is right from the start of the tick that has the pick, before the move, and at once when the picked slot is changed between two ticks, as by a click in the inventory. A [move](combat.md#moves) is the exception: until its last tick is done a pick is dropped, and the hand keeps the weapon that the move began with, whatever is put in the slot.

A new player has `test:iron_axe` in the first slot, picked, and nothing in the armour slots.

Play shows the nine slots along the bottom of the screen, with the picked one marked. While a screen is open they aren't drawn, and the inventory marks the picked slot in its own hotbar ([the hotbar in play](menus.md#the-hotbar-in-play)).

**(planned)** ([todo](../todo/general-first-fight.md), step 6): `WeaponType` gets one more field, `edge`, for its [hits](combat.md#hits): the stretch that hits, as two fractions of the way from the grip to the tip.

### A weapon's sprite

The weapon in `ArmPair::weapon` is drawn in the creature's front hand ([poses](kinematics.md#poses)), by `WeaponType::sprite` and these:

| Field | What it is |
| --- | --- |
| `length` | From the grip to the tip, in blocks. More than 0 |
| `grip`, `tip` | Two different points on the sprite, as fractions of its size. The hand is at the grip |

The sprite is scaled so that the grip and the tip are `length` apart, whatever its size in pixels, and turned about the grip. The weapon's angle is that of the line from the grip to the tip, measured as [a segment's](kinematics.md#angles).

**How to draw one:** pointing any way, with the side that strikes on the left of the line from the grip to the tip. `test:iron_axe` points up and to the right, with its blade on the upper left. The sprite is drawn as it is on a creature facing left, and mirrored on one facing right, so that the blade leads a swing forward both ways.

Of a `HeldWeapon::DualWield`, only the first weapon is drawn. Nothing makes one yet.

### The tooltip

`generate_tooltip` writes rich text lines ([rendering](rendering.md#rich-text)): the name, centred, in the palette's colour at brightness 0.55; a rule in its darkest colour; and, for a weapon, its weight. Its top-left corner is at the mouse, moved to the nearest whole pixel ([rendering](rendering.md#rich-text)), and it is drawn over the palette's `background` window. Hovering and clicks use the mouse's exact position.

Affixes and `get_next_rarity` are types with nothing using them yet.

## Interfaces

- **Reads:** the items and palette registries.
- **Driven by:** the inventory screen's slots ([menus](menus.md#widgets)), and the keys 1 to 9 ([main-loop](main-loop.md#the-tick)).

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `tooltip.max_width` | [the params file](data.md#the-params-file) | Where a tooltip's lines wrap | canvas pixels |

## Edge cases

- **A tooltip near the canvas's right or bottom edge** is cut off there: it always starts at the mouse. In the inventory that happens over the last hotbar slot and the last column of the 18 inventory slots.
- **An item whose key isn't registered** panics when its slot is drawn or picked, or when a creature that holds it as a weapon is drawn. So does a held item that isn't a weapon.

## Deferred

None.

## Rationale

None.
