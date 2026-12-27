use data::params::Params;
use data::ui::SlotBinding;
use glam::vec2;
use render::canvas::Canvas;
use render::creature::draw_creature;
use render::overlay::draw_overlay;
use render::scene::draw_scene;
use sim::creature::Creature;
use sim::player::Actions;

use crate::controls::update_controls;
use crate::replay::Tape;
use crate::runtime::{Inputs, Key};
use crate::state::InGameState;

#[cfg(test)]
mod tests;

/// The screen that E opens.
const INVENTORY: &str = "soulrend:inventory";

/// A frame of play is `read_inputs`, `advance` and `draw`, in this order.
impl InGameState {
    /// E opens the inventory, or closes the screen on top. While one is
    /// open the player is asked for nothing, and a press that no tick has had yet
    /// is dropped. A script takes the place of the keys for the player, and of no
    /// others.
    pub fn read_inputs(&mut self, inputs: &Inputs) {
        let had_screen = !self.open_screens.is_empty();
        // First, so that the ticks of this frame go by what it leaves open.
        if inputs.is_pressed(Key::E) {
            let closed = self.open_screens.pop();
            if closed.is_none() {
                self.open_screens.push(INVENTORY.to_string());
            }
        }
        if matches!(self.tape, Tape::Play(_)) {
            return;
        }
        if !self.open_screens.is_empty() {
            self.actions = Actions::new();
        } else {
            update_controls(&mut self.actions, inputs);
            // What was clicked is the last picture, which had the screen in it.
            if had_screen {
                self.actions.strike = false;
                self.actions.parry = false;
            }
        }
    }

    /// Runs the ticks that are due after a frame of `frame_time` seconds, which
    /// can be none. It draws nothing, so it needs no graphics device.
    pub fn advance(&mut self, frame_time: f32, params: &Params) {
        for _ in 0..self.clock.ticks(frame_time) {
            if self.script_is_over() {
                break;
            }
            self.previous = self.instance.creatures().cloned().collect();
            match &mut self.tape {
                Tape::Play(playback) => playback.step(&mut self.instance, params),
                tape => {
                    if let Tape::Record(recording) = tape {
                        recording.tick(&self.actions);
                    }
                    sim::step(&mut self.instance, &self.actions, params);
                    self.actions.clear_presses();
                }
            }
            self.refused = if self.instance.player.creature.is_refused {
                Some(0)
            } else {
                self.refused.map(|ticks| ticks.saturating_add(1))
            };
        }
    }

    /// A script has had its last tick. Never true without one.
    pub fn script_is_over(&self) -> bool {
        matches!(&self.tape, Tape::Play(playback) if self.instance.tick >= playback.end())
    }

    /// Exchanges a slot of the inventory with what the mouse holds. A screen does
    /// this between two ticks. A script has its own swaps, so then it does
    /// nothing.
    pub fn swap_with_mouse(&mut self, slot: &SlotBinding) {
        match &mut self.tape {
            Tape::Play(_) => return,
            Tape::Record(recording) => recording.swap(slot),
            Tape::Off => {}
        }
        let player = &mut self.instance.player;
        player.swap_slots((slot, &SlotBinding::Mouse));
    }

    /// Draws the instance between its last two ticks, by the time since then, and
    /// the debug overlay over it if that is on.
    pub fn draw(&self, canvas: &mut Canvas, overlay: bool, params: &Params) {
        let shown = self.shown();
        let scene = self.instance.scene();
        // The same creatures for everything, so that they, the ground and the
        // overlay don't shake against each other.
        let player = &shown[0];
        let movement = &player.movement;
        // With the body and not the hitbox, which goes up a step at once.
        let behind = vec2(0.0, player.kinematics.behind);
        let middle = movement.position + movement.size / 2.0 + behind;
        let centre = self.camera.unwrap_or(middle).into();
        draw_scene(canvas, scene, centre);
        // The player last, so that it is over the others.
        for creature in shown.iter().rev() {
            if creature.shares_scene(player) {
                draw_creature(canvas, creature, scene, centre);
            }
        }
        if overlay {
            draw_overlay(canvas, &self.instance, &shown, centre, params);
        }
    }

    /// Every creature as this frame shows it, in the instance's order: the player
    /// first.
    fn shown(&self) -> Vec<Creature> {
        let part = self.clock.part();
        let creatures = self.previous.iter().zip(self.instance.creatures());
        creatures
            .map(|(previous, current)| Creature::between(previous, current, part))
            .collect()
    }
}
