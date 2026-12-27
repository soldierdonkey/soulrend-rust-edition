# menus

## Summary

A screen is a data file ([JSON or RON](data.md#from-json-to-ron)): a window, a list of widgets and what some keys do. The game draws it, finds what the mouse is on, and turns a click into an action.

## Decisions

- The Canvas row in [decisions](../decisions.md#decisions).
- The Content row in [decisions](../decisions.md#decisions).
- The Menus and Screens over play rows in [decisions](../decisions.md#decisions).

## Model

All in `data`:

- **`UiScreenRegistryData`**: `window: WindowType`, `widgets: WidgetList` and, if it has any, `keys`, a list of each `Key` and its action. A short example is the main menu's file, [`data.ron`](../../game/assets/soulrend/gui/background/main_menu/data.ron); how each type is written is in [data](data.md#from-json-to-ron).
- **`WindowType`**: `Ui` (a three-patch window with a place and a size), `Background` (a full-canvas sprite) or `None`.
- **`WidgetElement`**: `position`, `size` and a `WidgetKind`: `Label`, `TextButton`, `SpriteButton`, `InventorySlot`, `SlotGrid` or `Group`.
- **`Centering`**: `Center`, `Coordinates(x, y)` or `Mouse`.
- **`UiAction`**: `CloseCurrentMenu`, `StartInstance`, `SwitchItemWithMouse`, `OpenMenu`.

## Behaviour

### Layout

Positions are of centres. A widget's `Coordinates` are measured from its window's centre, and a group's widgets from the group's centre. `Center` is that centre itself, and for a window it is the canvas's. Sizes are canvas pixels.

A `SlotGrid` lists its `slots`, which fill rows of `columns` from the top left, with `gap` between them both ways. The widget's `size` is the whole grid's, so each slot's size follows from it: four slots in one column of 120x540 with a gap of 20 are 120x120. Its `sprite` is the skin of every slot, and `picked` the mark of [the picked one](#widgets).

### Widgets

`Runtime::draw_screen(canvas, id, inputs)` draws the window, then the widgets in order. A button picks its skin by state: `<sprite>/normal`, `/hover` or `/pressed`. A slot has only the first two. A `SlotGrid` that names a `picked` three-patch draws it over the skin of [the picked hotbar slot](items.md#the-weapon-in-hand), under the item, whether the slot is hovered or not. The tooltip of the hovered slot's item, if it has one, is drawn last, on top of everything.

A `Label` is plain text from its left edge. A `TextButton`'s text is in the middle. Both are halfway up, measured from the top of the text's highest letter to the bottom of its lowest, so text with no letter below the line sits a little higher.

**The hovered widget** is the topmost one under the mouse, so the last drawn. At most one is hovered, and only that one lights up, shows a tooltip or is clicked. Labels, windows, backgrounds and disabled slots are never hovered, and what is under them still is: the item that the mouse holds is a disabled slot.

**A click** is a press and a release of the left button on the same widget, and does one thing. It is carried out after everything is drawn. A press that began elsewhere does nothing when it is dragged onto a widget and let go, and doesn't make it look pressed. Dragged off a widget and back, a press is on it again: it looks pressed, and letting go is a click. A press and a release within one frame are a click too.

### The stack

Menus are a stack of screens, in play and outside it. Only the one on top is drawn, and only it gets the mouse and the keys.

- **`OpenMenu(key)`** puts a screen on top. A screen that [needs an instance](#screens-today) opens only in play: outside it, that is a panic that names the screen.
- **`CloseCurrentMenu`** takes the top one off, which goes back to the one below, or to play. On the main menu it does nothing.
- **Escape** does the same on every screen. In play with no screen open, it leaves the instance.
- **`StartInstance`** starts play in a new instance, with no screen open.
- **Outside play** the first screen is always the main menu. After leaving an instance, the stack is the main menu with the instance manager on top.

**In one frame**, a click comes first, then the screen's keys in the order of its list, then Escape. Once one of them has left the screen, by opening or closing one or starting play, the rest do nothing: one press does one thing.

### Keys

A screen's `keys` are written `keys: [(Space, StartInstance)]`. A press carries out the action, as a click on a button would. Escape and E aren't allowed in the list, since the game uses them on every screen: [`--check assets`](data.md#the-check) finds them.

### A screen over play

`InGameState::open_screens` is the stack of the screens that are open over play, which can be empty. A new instance has none, and so has a script when it starts.

- **E** opens the inventory. If any screen is open, E closes the one on top. Holding E does nothing more.

- **Drawing.** The top screen is over the scene, every creature in it, the debug overlay and the prompt. [Play's hotbar](#the-hotbar-in-play) and [bars](#the-bars-in-play) aren't drawn.
- **Play goes on** under it: ticks run. The keys for the player (W, A, S, D, R and 1 to 9) and the mouse buttons' strike and parry are ignored, so the player falls, and slows down by friction.
- **Which ticks.** E is read before the ticks of its frame, so all of them go by what it leaves open. W, R, a number or a mouse button pressed before that, and not yet had by a tick, is dropped. So is a press while a screen is open. A held W, A, S, D or left Shift counts again when the screen closes: at once with E, and from the next frame with Close or Escape. A held W then jumps, as it does on each landing. R and the numbers are presses only, so one held through the closing does nothing. A mouse button pressed in the frame in which E closes the screen is dropped too, since the picture that was clicked had the screen in it.
- **Comma and Period** work as with no screen.
- **The prompt** at the top says that Escape closes the menu, in place of that it exits the instance.
- **Close** is carried out after the screen is drawn, so the frame of the click still shows it, and the next frame doesn't. The instance is untouched, and an item that the mouse holds stays in `mouse_slot`.
- **Escape** closes the top screen and stays in the instance, with the same result as Close. Only with none open does it leave the instance. A click on Close in the same frame leaves nothing for Escape to do ([above](#the-stack)).
- **In a [recording](debug-tools.md#recording-one)** are the slots that were swapped, and the ticks with nothing asked for. While a [script](debug-tools.md#playing-one) plays, E and Escape work and the script goes on: its input isn't the keyboard's.
- **It isn't simulation state.** It isn't in `Instance`, so it isn't in a [state dump or the digest](headless-render.md#the-state-dump), or in a recording.

### The hotbar in play

With no screen open, play draws the nine hotbar slots in a row at the bottom, over the scene, every creature in it and the debug overlay, with [the picked one](items.md#the-weapon-in-hand) marked by a white frame. The mouse does nothing to them: no slot lights up, shows a tooltip or is clicked.

While a screen is open they aren't drawn. The inventory has the same nine slots, which can be clicked, and marks the picked one itself.

Their places are in a screen's file, `soulrend:hotbar`, which nothing opens.

### The bars in play

With no screen open, two bars are at the bottom left, beside the hotbar: the player's `hp` in red, and their [stamina](combat.md#stamina) in green under it. Each is as full as what is left of the maximum. No other creature has one.

- **A press for which there is no stamina** lights up the whole of the stamina's bar in white, which fades over `bars.flash` ticks. Another such press starts it again. How long ago the last one was is in `InGameState::refused`.
- **They show the last tick,** and not a point between two, as bodies do.

### Screens today

`soulrend:background/main_menu` is the main menu. `soulrend:inventory` has the armour slots, the 18 inventory slots in 3 rows of 6, the hotbar slots, with the picked one marked by a white frame, and a Close button. E opens it in play ([above](#a-screen-over-play)). `soulrend:instance_manager` and `soulrend:instance_creator` are two lines of red text and two buttons each. `soulrend:hotbar` is [play's hotbar](#the-hotbar-in-play). In the manager, Space and "New instance" open the creator. In the creator, Space and "Create" start an instance. "Back" does what Escape does.

`UiScreenRegistryData::needs_instance` says whether a screen works only in play: it has an inventory slot or a grid of them, or a button or key whose action uses the inventory (`SwitchItemWithMouse`), in a group or not. Of today's, the inventory and the hotbar do.

Any screen can be seen without the game: a headless run saves it as a picture ([headless-render](headless-render.md#a-menu-screen)).

## Interfaces

- **Reads:** the screen, item and three-patch registries, the frame's [`Inputs`](main-loop.md#model) for the mouse, E and Escape, and the player's inventory for slots.
- **Writes:** `Runtime::current_state` with the stack in it, and the inventory on a swap. `update_screen` returns the actions it carried out.
- **Called by:** `draw_state`, in every state ([main-loop](main-loop.md#interfaces)). It calls `draw_hotbar` and `draw_bars` too, in play with no screen open.

## Tunables

| Key | Where | What it controls | Unit |
| --- | --- | --- | --- |
| `prompts` | [the params file](data.md#the-params-file) | The size and place of the red line in play | canvas pixels |
| `bars` | same | The size and place of [the bars](#the-bars-in-play), and how long a flash lasts | canvas pixels, ticks |

## Edge cases

- **An inventory slot outside `InGame`** panics.
- **E in the frame of another key or a click.** E comes first. So a click in the frame in which E closes the screen does nothing. With Escape, E opens a screen that Escape closes, or closes the one that is open, and then Escape leaves the instance.
- **A `SpriteButton` whose texture isn't there** isn't drawn, but can still be clicked. A missing window skin or background panics.

## Deferred

Until a screen needs them: moving through a screen with the keyboard or a gamepad, animations, and automatic layout.

## Rationale

- **Bars in a corner,** and not one beside each creature or only its pose: what the player weighs before every swing is exact, and always in one place.
- **A stack,** and not one screen that replaces another or a state for each menu: going back always works, so one screen, such as settings, can be opened from both the main menu and play.
- **Escape is in code,** and the other keys are in a list on the screen: no screen can forget Escape, or go back twice in play.
- **Play's hotbar isn't drawn under a screen,** since the inventory has the same nine slots: they would show twice, and only one row can be clicked. Keeping it under every screen was considered, and leaving it out only under one with hotbar slots of its own.
