# menus

## Summary

A screen is a data file ([JSON or RON](data.md#from-json-to-ron)): a window and a list of widgets. The game draws it, finds what the mouse is on, and turns a click into an action.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).
- The Content row in [decisions](../decisions.md#decisions).

## Model

All in `data`:

- **`UiScreenRegistryData`**: `window: WindowType` and `widgets: WidgetList`. A short example is the main menu's file, [`data.ron`](../../game/assets/soulrend/gui/background/main_menu/data.ron); how each type is written is in [data](data.md#from-json-to-ron).
- **`WindowType`**: `Ui` (a three-patch window with a place and a size), `Background` (a full-canvas sprite) or `None`.
- **`WidgetElement`**: `position`, `size` and a `WidgetKind`: `TextButton`, `SpriteButton`, `InventorySlot` or `Group`.
- **`Centering`**: `Center`, `Coordinates(x, y)` or `Mouse`.
- **`UiAction`**: `CloseCurrentMenu`, `EnterInstanceManager`, `SwitchItemWithMouse`, `OpenMenu`, `Tooltip`.

## Behaviour

### Layout

Positions are of centres. A widget's `Coordinates` are measured from its window's centre, and a group's widgets from the group's centre. Sizes are canvas pixels.

### Widgets

`Runtime::render_screen(canvas, id, inputs)` draws the window, then the widgets in order. A button picks its skin by state: `<sprite>/normal`, `/hover` or `/pressed`. A slot has only the first two. A release of the left button over a widget is a click. The actions are collected and carried out after everything is drawn, so a tooltip is on top.

`CloseCurrentMenu` closes [the screen that is open over play](#a-screen-over-play), and does nothing if there is none. `OpenMenu` isn't handled yet and panics; no screen uses it.

### A screen over play

`InGameState::open_screen` is the key of the screen that is open over play, or none. A new instance has none. No key opens one yet: which key opens the inventory, and whether play pauses under it, aren't decided.

- **Drawing.** The screen is on top of the scene, the player, the debug overlay and the prompt.
- **Play goes on** under it: ticks run, and the keys still move the player.
- **Close** is carried out after the screen is drawn, so the frame of the click still shows it, and the next frame doesn't. The instance is untouched, and an item that the mouse holds stays in `mouse_slot`.
- **Escape** leaves the instance, as with no screen open, and the screen goes with it. A click in the same frame is carried out first, so a slot it swaps is in a [recording](debug-tools.md#recording-one).
- **It isn't simulation state.** It isn't in `Instance`, so it isn't in a [state dump or the digest](headless-render.md#the-state-dump), or in a recording.

### Screens today

`soulrend:background/main_menu` is the main menu. `soulrend:inventory` has the armour and hotbar slots and a Close button, but no widgets for the 18 inventory slots. Nothing opens it in play yet ([above](#a-screen-over-play)). The instance manager and creator are plain text and keys, not screens.

`UiScreenRegistryData::needs_instance` says whether a screen works only in play: it has an inventory slot, or a button whose action uses the inventory (`SwitchItemWithMouse` or `Tooltip`), in a group or not. Of today's, only the inventory does.

Any screen can be seen without the game: a headless run saves it as a picture ([headless-render](headless-render.md#a-menu-screen)).

## Interfaces

- **Reads:** the screen, item and three-patch registries, the frame's [`Inputs`](main-loop.md#model) for the mouse, and the player's inventory for slots.
- **Writes:** `Runtime::current_state`, `InGameState::open_screen`, and the inventory on a swap. `render_screen` returns the actions it carried out.
- **Called by:** `main_menu`, `draw_state` for the screen open over play, and `draw_screen` for a headless run ([main-loop](main-loop.md#interfaces)).

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `prompts` | [the params file](data.md#the-params-file) | The size and places of the red lines on the instance screens and in play | canvas pixels |

## Edge cases

- **An inventory slot or tooltip outside `InGame`** panics.
- **`Center` on a widget** centres it on the canvas, not on its window. Use `Coordinates` for widgets.
- **A click where two widgets overlap** does both actions, in list order.
- **A `SpriteButton` whose texture isn't there** isn't drawn, but can still be clicked. A missing window skin or background panics.

## Deferred

None.

## Rationale

None.
