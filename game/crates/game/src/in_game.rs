use render::canvas::Canvas;
use render::player::draw_player;
use render::scene::draw_scene;
use sim::creature::Creature;

use crate::controls::update_controls;
use crate::runtime::Inputs;
use crate::state::InGameState;

#[cfg(test)]
mod tests;

/// A frame of play is `read_inputs`, `advance` and `draw`, in this order.
impl InGameState {
    pub fn read_inputs(&mut self, inputs: &Inputs) {
        update_controls(&mut self.actions, inputs);
    }

    /// Runs the ticks that are due after a frame of `frame_time` seconds, which
    /// can be none. It draws nothing, so it needs no graphics device.
    pub fn advance(&mut self, frame_time: f32) {
        for _ in 0..self.clock.ticks(frame_time) {
            self.previous = self.instance.player.creature.clone();
            sim::step(&mut self.instance, &self.actions);
            self.actions.clear_presses();
        }
    }

    /// Draws the instance between its last two ticks, by the time since then.
    pub fn draw(&self, canvas: &mut Canvas) {
        let creature = self.shown();
        let scene = self.instance.scene();
        // The same creature for both, so that the player and the ground don't
        // shake against each other.
        let movement = &creature.movement;
        let player = movement.position + movement.size / 2.0;
        let centre = self.camera.unwrap_or(player).into();
        draw_scene(canvas, scene, centre);
        draw_player(canvas, &creature, scene, centre);
    }

    /// The player's creature as this frame shows it.
    fn shown(&self) -> Creature {
        let current = &self.instance.player.creature;
        Creature::between(&self.previous, current, self.clock.part())
    }
}
