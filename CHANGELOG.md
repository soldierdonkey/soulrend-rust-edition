# Changelog

Newest first. One line per change that a player would notice, starting with the feature name ([AGENTS.md](AGENTS.md) rule 6).

## Unreleased

- movement: a light hit, such as the sword's, no longer throws the player off a ledge. It shakes them and holds up a climb for a moment. The axe still throws them off, and so do two light hits close together.
- movement: hanging from a ledge, the player jumps away from the wall with W and the direction away from it, and can catch another ledge.
- combat: swings and parries cost stamina, the dummy's too. It comes back quickly once the player holds off for a moment. With none left a click does nothing.
- menus: play shows the player's `hp` and stamina in two bars at the bottom left. The stamina's flashes at a click for which none is left.
- debug-tools: Comma also shows each creature's stamina.
- kinematics: the player and the dummy turn round part by part, the head first and the weapon last, where they snapped to the other side. The controls answer as fast as before.
- items: a new player has an iron sword in the second hotbar slot, beside the axe.
- combat: the sword slashes in half a second, without stopping the player's walk. It takes less `hp` than the axe and hardly pushes. It has a quick parry too.
- movement: with left Shift held, the player catches a ledge out of a jump and hangs from it. A press of W climbs up. Ledges of up to 8 blocks are in reach. A hit makes the player let go.
- movement: the player walks up and down steps of one block with no jump.
- movement: the player takes a tenth of a second to get to full speed. A jump pressed just before landing or just after leaving a ledge still counts.
- movement: the player walks slower for their size, at 9 blocks a second, and a jump is lower and quicker: it gets onto a rise of 5 blocks and not of 6.
- world: a new instance has a far larger map, about seven views across and three high.
- rendering: far more of the map is in view, 60 x 33.75 blocks where it was 15 x 8.4. Tiles are a quarter of the size, and the player is half as large on the screen.
- kinematics: the player is two blocks wide and four high, where it was one by two.
- combat: a fallen creature with a roof too low to stand under crawls, and gets up as soon as there is room. The player holds A or D for it.
- combat: a creature that falls goes limp: it topples, lies where it lands and gets up again. It can roll off a ledge, and a hit while it is down keeps it there longer.
- combat: the right mouse button parries with the axe. A blow from the front that lands just after the press takes no `hp`, and makes the attacker stumble back, long enough for a swing right after it to knock them down. Pressed too early, the player can fall.
- combat: the dummy in `duel` turns to face the player as it starts each swing.
- combat: a dummy can swing back, in the test scene `duel`. Its axe takes `hp` from the player and pushes them back. Hit in the blow of a swing or after it, the player falls and can't act for a second.
- combat: a swing that hits nothing pulls the player a step forward. Right against a wall it falls.
- combat: a hit pushes a dummy back. It leans away and steps to catch itself, and it falls beside a wall or when its `hp` runs out. A fallen one stays down for a second, and has full `hp` again if it had none.
- combat: the player holds the axe up, ready to swing, where it pointed straight ahead.
- combat: the left mouse button swings the axe overhead. The player slows down, and can't turn or jump until the swing ends. It takes `hp` from a dummy that it hits.
- debug-tools: Comma shows how each creature is pushed, as a blue line, and its state of balance, in place of whether it is on the ground, which the colour of its box says.
- debug-tools: Comma also shows each creature's `hp`, the area a swing has covered and the part it hit.
- menus: play shows the nine hotbar slots along the bottom, with the picked one marked.
- menus: the inventory marks the picked hotbar slot with a white frame.
- items: the keys 1 to 9 pick a hotbar slot, and the player holds the weapon in it. A new player has the axe in the first one, where it was in the head slot.
- kinematics: holding S on the ground ducks: the body goes down and the walk slows.
- menus: the inventory shows its 18 main slots, so items can be kept in them.
- menus: the instance manager and the instance creator have buttons, which do the same as Space and Escape.
- menus: a button or a slot is clicked only if the mouse button was pressed on it as well as let go on it.
- menus: E opens the inventory in play, and closes it. The world keeps running, but the player ignores the keys until it closes. Escape closes it too, and leaves the instance only when it isn't open.
- debug-tools: Comma shows the player's hitbox, the solid tiles near it, its speed and its position over the game, and hides them again.
- main-loop: a very quick tap on W always jumps when the player is on the ground, where it could be missed.
- main-loop: the player no longer sinks into the ground after the game stalls, such as when the window is minimised and brought back.
- main-loop: the player moves in the same way at any frame rate.
- kinematics: the player is drawn, as a body one block wide and two high whose legs step as it walks.
- rendering: the game needs a graphics driver for Metal, Vulkan or DirectX 12, where it used OpenGL.
- main-loop: on macOS, the Dock shows a plain icon in place of the logo of the library the game was built on.
- main-loop: on macOS, leaving fullscreen gives a window as big as the screen, where it was 800x600.
- rendering: the picture is sharper on a high-density display such as a Retina one, where it was drawn at half the resolution and enlarged.
- main-loop: keys no longer stay held down after you switch to another window while holding them.
- kinematics: creating an instance starts play, where it used to stop the game with an error.
- rendering: all text is drawn in a new font, Soulrend MC, with sizes adjusted to fit it.

This file starts with the restructure of 2026-12-22, which changed nothing a player would notice; earlier changes are in the git history.
