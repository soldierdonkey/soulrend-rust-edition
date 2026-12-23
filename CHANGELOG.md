# Changelog

Newest first. One line per change that a player would notice, starting with the feature name ([AGENTS.md](AGENTS.md) rule 6).

## Unreleased

- kinematics: creating an instance starts play, where it used to stop the game with an error. The player isn't drawn yet.
- rendering: the picture is sharper on a high-density display such as a Retina one, where it was drawn at half the resolution and enlarged.
- main-loop: keys no longer stay held down after you switch to another window while holding them.
- rendering: all text is drawn in a new font, Soulrend MC, with sizes adjusted to fit it.

This file starts with the restructure of 2026-12-22, which changed nothing a player would notice; earlier changes are in the git history.
