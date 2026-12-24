# menus

## Summary

A screen is JSON: a window and a list of widgets. The game draws it, finds what the mouse is on, and turns a click into an action.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).
- The Content row in [decisions](../decisions.md#decisions).

## Model

All in `data`:

- **`UiScreenRegistryData`**: `window: WindowType` and `widgets: WidgetList`.
- **`WindowType`**: `Ui` (a three-patch window with a place and a size), `Background` (a full-canvas sprite) or `None`.
- **`WidgetElement`**: `position`, `size` and a `WidgetKind`: `TextButton`, `SpriteButton`, `InventorySlot` or `Group`.
- **`Centering`**: `Center`, `Coordinates(x, y)` or `Mouse`.
- **`UiAction`**: `CloseCurrentMenu`, `EnterInstanceManager`, `SwitchItemWithMouse`, `OpenMenu`, `Tooltip`.

## Behaviour

### Layout

Positions are of centres. A widget's `Coordinates` are measured from its window's centre, and a group's widgets from the group's centre. Sizes are canvas pixels.

### Widgets

`Runtime::render_screen(canvas, id, inputs)` draws the window, then the widgets in order. A button picks its skin by state: `<sprite>/normal`, `/hover` or `/pressed`. A slot has only the first two. A release of the left button over a widget is a click. The actions are collected and carried out after everything is drawn, so a tooltip is on top.

`CloseCurrentMenu` and `OpenMenu` aren't handled yet and panic.

### Screens today

`soulrend:background/main_menu` is the main menu. `soulrend:inventory` has the armour and hotbar slots, but no widgets for the 18 inventory slots, and its Close button isn't handled ([above](#widgets)). Its call in `game/crates/game/src/frame.rs` is commented out. The instance manager and creator are plain text and keys, not screens.

`UiScreenRegistryData::needs_instance` says whether a screen works only in play: it has an inventory slot, or a button whose action uses the inventory (`SwitchItemWithMouse` or `Tooltip`), in a group or not. Of today's, only the inventory does.

Any screen can be seen without the game: a headless run saves it as a picture ([headless-render](headless-render.md#a-menu-screen)).

## Interfaces

- **Reads:** the screen, item and three-patch registries, the frame's [`Inputs`](main-loop.md#model) for the mouse, and the player's inventory for slots.
- **Writes:** `Runtime::current_state`, and the inventory on a swap. `render_screen` returns the actions it carried out.
- **Called by:** `main_menu`, and `draw_screen` for a headless run ([main-loop](main-loop.md#interfaces)).

## Tunables

None.

## Edge cases

- **An inventory slot or tooltip outside `InGame`** panics.
- **`Center` on a widget** centres it on the canvas, not on its window. Use `Coordinates` for widgets.
- **A click where two widgets overlap** does both actions, in list order.
- **A `SpriteButton` whose texture isn't there** isn't drawn, but can still be clicked. A missing window skin or background panics.
- **An inventory slot's skin** is always `ITEM_SIZE`, whatever the widget's `size`.

## Deferred

None.

## Rationale

None.
