use render::canvas::Canvas;
use render::player::draw_player;
use render::scene::draw_scene;

use crate::controls::update_controls;
use crate::runtime::Inputs;
use crate::state::InGameState;

/// A frame of play is these three, in this order.
impl InGameState {
    pub fn read_inputs(&mut self, inputs: &Inputs) {
        update_controls(&mut self.actions, inputs);
    }

    /// Moves the instance on by `frame_time`, in seconds. It draws nothing, so
    /// it needs no graphics device.
    pub fn advance(&mut self, frame_time: f32) {
        let player = &mut self.instance.player;
        player.actions = self.actions.clone();
        let scene = self.instance.environment.scene_of(&player.creature);
        player.move_player(&scene.tiles, frame_time);
    }

    pub fn draw(&self, canvas: &mut Canvas) {
        let creature = &self.instance.player.creature;
        let scene = self.instance.scene();
        let movement = &creature.movement;
        let centre = (movement.position + movement.size / 2.0).into();
        draw_scene(canvas, scene, centre);
        draw_player(canvas, creature, scene, centre);
    }
}
