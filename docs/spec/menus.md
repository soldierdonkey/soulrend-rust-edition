# menus

## Summary

A screen is a data file ([JSON or RON](data.md#from-json-to-ron)): a window, a list of widgets and what some keys do. The game draws it, finds what the mouse is on, and turns a click into an action.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).
- The Content row in [decisions](../decisions.md#decisions).
- The Screens over play row in [decisions](../decisions.md#decisions).

## Model

All in `data`:

- **`UiScreenRegistryData`**: `window: WindowType`, `widgets: WidgetList` and, if it has any, `keys`, a list of each `Key` and its action. A short example is the main menu's file, [`data.ron`](../../game/assets/soulrend/gui/background/main_menu/data.ron); how each type is written is in [data](data.md#from-json-to-ron).
- **`WindowType`**: `Ui` (a three-patch window with a place and a size), `Background` (a full-canvas sprite) or `None`.
- **`WidgetElement`**: `position`, `size` and a `WidgetKind`: `Label`, `TextButton`, `SpriteButton`, `InventorySlot`, `SlotGrid` or `Group`.
- **`Centering`**: `Center`, `Coordinates(x, y)` or `Mouse`.
- **`UiAction`**: `CloseCurrentMenu`, `EnterInstanceManager`, `StartInstance`, `SwitchItemWithMouse`, `OpenMenu`.

## Behaviour

### Layout

Positions are of centres. A widget's `Coordinates` are measured from its window's centre, and a group's widgets from the group's centre. `Center` is that centre itself, and for a window it is the canvas's. Sizes are canvas pixels.

A `SlotGrid` lists its `slots`, which fill rows of `columns` from the top left, with `gap` between them both ways. The widget's `size` is the whole grid's, so each slot's size follows from it: four slots in one column of 120x540 with a gap of 20 are 120x120.

### Widgets

`Runtime::render_screen(canvas, id, inputs)` draws the window, then the widgets in order. A button picks its skin by state: `<sprite>/normal`, `/hover` or `/pressed`. A slot has only the first two. The tooltip of the hovered slot's item, if it has one, is drawn last, on top of everything.

A `Label` is plain text from its left edge. A `TextButton`'s text is in the middle. Both are halfway up, measured from the top of the text's highest letter to the bottom of its lowest, so text with no letter below the line sits a little lower.

**The hovered widget** is the topmost one under the mouse, so the last drawn. At most one is hovered, and only that one lights up, shows a tooltip or is clicked. Labels, windows, backgrounds and disabled slots are never hovered, and what is under them still is: the item that the mouse holds is a disabled slot.

**A click** is a press and a release of the left button on the same widget, and does one thing. It is carried out after everything is drawn. A press that began elsewhere does nothing when it is dragged onto a widget and let go, and doesn't make it look pressed. Dragged off a widget and back, a press is on it again: it looks pressed, and letting go is a click. A press and a release within one frame are a click too.

`CloseCurrentMenu` closes [the screen that is open over play](#a-screen-over-play), and does nothing if there is none. `OpenMenu` isn't handled yet and panics; no screen that is opened uses it. `StartInstance` starts play in a new instance.

### Keys

A screen's `keys` are written `keys: [(Space, StartInstance)]`. Nothing carries them out yet. Escape and E aren't allowed in the list, since the game uses them on every screen: [`--check assets`](data.md#the-check) finds them.

### A screen over play

`InGameState::open_screen` is the key of the screen that is open over play, or none. A new instance has none, and so has a script when it starts.

- **E** opens the inventory. If a screen is open, E closes it. Holding E does nothing more.

- **Drawing.** The screen is on top of the scene, the player, the debug overlay and the prompt.
- **Play goes on** under it: ticks run. The keys for the player (W, A, S, D and R) are ignored, so the player falls, and slows down by friction.
- **Which ticks.** E is read before the ticks of its frame, so all of them go by what it leaves open. W or R pressed before that, and not yet had by a tick, is dropped. So is a press while a screen is open. A key still held when the screen closes counts again: at once with E, and from the next frame with Close or Escape. A held W then jumps, as it does on each landing.
- **Comma and Period** work as with no screen.
- **The prompt** at the top says that Escape closes the menu, in place of that it exits the instance.
- **Close** is carried out after the screen is drawn, so the frame of the click still shows it, and the next frame doesn't. The instance is untouched, and an item that the mouse holds stays in `mouse_slot`.
- **Escape** closes the screen and stays in the instance, with the same result as Close. Only with none open does it leave the instance. A click in the same frame is carried out first, and if that was on Close, Escape does nothing more: one press does one thing.
- **In a [recording](debug-tools.md#recording-one)** are the slots that were swapped, and the ticks with nothing asked for. While a [script](debug-tools.md#playing-one) plays, E and Escape work and the script goes on: its input isn't the keyboard's.
- **It isn't simulation state.** It isn't in `Instance`, so it isn't in a [state dump or the digest](headless-render.md#the-state-dump), or in a recording.

### Screens today

`soulrend:background/main_menu` is the main menu. `soulrend:inventory` has the armour and hotbar slots and a Close button, but no widgets for the 18 inventory slots. E opens it in play ([above](#a-screen-over-play)). `soulrend:instance_manager` and `soulrend:instance_creator` have the text of the instance manager and creator, which look the same but don't use these files yet.

`UiScreenRegistryData::needs_instance` says whether a screen works only in play: it has an inventory slot or a grid of them, or a button or key whose action uses the inventory (`SwitchItemWithMouse`), in a group or not. Of today's, only the inventory does.

Any screen can be seen without the game: a headless run saves it as a picture ([headless-render](headless-render.md#a-menu-screen)).

## Interfaces

- **Reads:** the screen, item and three-patch registries, the frame's [`Inputs`](main-loop.md#model) for the mouse, E and Escape, and the player's inventory for slots.
- **Writes:** `Runtime::current_state`, `InGameState::open_screen`, and the inventory on a swap. `render_screen` returns the actions it carried out.
- **Called by:** `main_menu`, `draw_state` for the screen open over play, and `draw_screen` for a headless run ([main-loop](main-loop.md#interfaces)).

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `prompts` | [the params file](data.md#the-params-file) | The size and places of the red lines on the instance screens and in play | canvas pixels |

## Edge cases

- **An inventory slot outside `InGame`** panics.
- **E in the frame of another key or a click.** E comes first. So a click in the frame in which E closes the screen does nothing. With Escape, E opens a screen that Escape closes, or closes the one that is open, and then Escape leaves the instance.
- **A `SpriteButton` whose texture isn't there** isn't drawn, but can still be clicked. A missing window skin or background panics.

## Deferred

None.

## Rationale

None.
