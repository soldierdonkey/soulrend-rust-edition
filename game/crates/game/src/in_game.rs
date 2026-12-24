use data::params::Params;
use data::ui::SlotBinding;
use render::canvas::Canvas;
use render::overlay::draw_overlay;
use render::player::draw_player;
use render::scene::draw_scene;
use sim::creature::Creature;

use crate::controls::update_controls;
use crate::replay::Tape;
use crate::runtime::Inputs;
use crate::state::InGameState;

#[cfg(test)]
mod tests;

/// A frame of play is `read_inputs`, `advance` and `draw`, in this order.
impl InGameState {
    /// A script takes the place of the keyboard.
    pub fn read_inputs(&mut self, inputs: &Inputs) {
        if !matches!(self.tape, Tape::Play(_)) {
            update_controls(&mut self.actions, inputs);
        }
    }

    /// Runs the ticks that are due after a frame of `frame_time` seconds, which
    /// can be none. It draws nothing, so it needs no graphics device.
    pub fn advance(&mut self, frame_time: f32, params: &Params) {
        for _ in 0..self.clock.ticks(frame_time) {
            if self.script_is_over() {
                break;
            }
            self.previous = self.instance.player.creature.clone();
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
        let inventory = &mut self.instance.player.inventory;
        inventory.swap_slots_safe((slot, &SlotBinding::Mouse));
    }

    /// Draws the instance between its last two ticks, by the time since then, and
    /// the debug overlay over it if that is on.
    pub fn draw(&self, canvas: &mut Canvas, overlay: bool, params: &Params) {
        let creature = self.shown();
        let scene = self.instance.scene();
        // The same creature for everything, so that the player, the ground and the
        // overlay don't shake against each other.
        let movement = &creature.movement;
        let player = movement.position + movement.size / 2.0;
        let centre = self.camera.unwrap_or(player).into();
        draw_scene(canvas, scene, centre);
        draw_player(canvas, &creature, scene, centre);
        if overlay {
            draw_overlay(canvas, &self.instance, &creature, centre, params);
        }
    }

    /// The player's creature as this frame shows it.
    fn shown(&self) -> Creature {
        let current = &self.instance.player.creature;
        Creature::between(&self.previous, current, self.clock.part())
    }
}
